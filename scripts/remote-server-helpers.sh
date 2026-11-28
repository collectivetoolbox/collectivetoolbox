#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# This file is part of Collective Toolbox, a database and document workspace and utilities.
# Copyright (C) 2026 Collective Toolbox Developers
# Contact: info@collectivetoolbox.com
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY
# WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
# A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License along
# with this program.  If not, see <https://www.gnu.org/licenses/>.
#
# Shared POSIX-safe SSH command quoting and remote HTTP/HTTPS polling/unlock helpers
# sourced by ./deploy and ./scripts/backup-server.
set -euo pipefail

cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.." || exit 1

# Quote an arbitrary string (including empty strings, spaces, quotes, '$', and
# newlines) as a single POSIX-sh single-quoted token safe for OpenSSH remote shells.
sh_quote() {
	printf "'%s'" "${1//\'/\'\\\'\'}"
}

# Build a remote command string invoking `bash -s --` with POSIX-quoted arguments
# while leaving stdin free for a heredoc script body.
build_remote_bash_s_cmd() {
	local cmd="bash -s --"
	local arg
	for arg in "$@"; do
		cmd+=" $(sh_quote "$arg")"
	done
	printf '%s' "$cmd"
}

# Build a remote command string invoking `bash -c <script> _` with POSIX-quoted
# script and positional parameters while leaving stdin free for secret payloads.
build_remote_bash_c_cmd() {
	local script_body="$1"
	shift
	local cmd="bash -c $(sh_quote "$script_body") _"
	local arg
	for arg in "$@"; do
		cmd+=" $(sh_quote "$arg")"
	done
	printf '%s' "$cmd"
}

read -r -d '' CTB_REMOTE_HTTP_HELPERS <<'REMOTE_HTTP_HELPERS_EOF' || true
ctb_cacert_file=""
ctb_token_file_cleanup=""

ctb_cleanup_http_helpers() {
	if [ -n "${ctb_cacert_file:-}" ] && [ -f "$ctb_cacert_file" ]; then
		rm "$ctb_cacert_file" || true
	fi
	if [ -n "${ctb_token_file_cleanup:-}" ] && [ -f "$ctb_token_file_cleanup" ]; then
		rm "$ctb_token_file_cleanup" || true
	fi
}
trap ctb_cleanup_http_helpers EXIT

ctb_init_endpoint_strategies() {
	local srv_user="$1"
	local ctb_bin="/home/${srv_user}/deploy/ctoolbox"
	local settings_file="/home/${srv_user}/.local/share/collectivetoolbox/config/pc_settings.json"

	ctb_web_port=8080
	ctb_proto="http"
	ctb_domain_name=""
	ctb_bind_to_ip=""
	ctb_tls_cert=""
	ctb_tls_client_ca=""

	if [ -f "$settings_file" ]; then
		ctb_tls_cert=$("$ctb_bin" jq -r '.tls_certificate // empty' "$settings_file" 2>/dev/null || true)
		ctb_tls_client_ca=$("$ctb_bin" jq -r '.tls_client_verification_cert // empty' "$settings_file" 2>/dev/null || true)
		local https_port http_port
		https_port=$("$ctb_bin" jq -r '.fixed_https_port // empty' "$settings_file" 2>/dev/null || true)
		http_port=$("$ctb_bin" jq -r '.fixed_http_port // empty' "$settings_file" 2>/dev/null || true)
		ctb_domain_name=$("$ctb_bin" jq -r '.domain_name // empty' "$settings_file" 2>/dev/null || true)
		ctb_bind_to_ip=$("$ctb_bin" jq -r '.bind_to_ip // empty' "$settings_file" 2>/dev/null || true)

		if [ -n "$ctb_tls_cert" ]; then
			ctb_proto="https"
			ctb_web_port="${https_port:-8443}"
		else
			ctb_proto="http"
			ctb_web_port="${http_port:-8080}"
		fi
	fi

	if [ -z "$ctb_bind_to_ip" ] || [ "$ctb_bind_to_ip" = "0.0.0.0" ] || [ "$ctb_bind_to_ip" = "::" ] || [ "$ctb_bind_to_ip" = "127.0.0.1" ]; then
		ctb_connect_ip="127.0.0.1"
	else
		ctb_connect_ip="$ctb_bind_to_ip"
	fi

	if [ -n "${ctb_cacert_file:-}" ] && [ -f "$ctb_cacert_file" ]; then
		rm "$ctb_cacert_file" || true
		ctb_cacert_file=""
	fi

	ctb_strategies=()
	if [ "$ctb_proto" = "http" ]; then
		ctb_display_url="http://${ctb_connect_ip}:${ctb_web_port}"
		ctb_strategies=("direct_http")
	else
		if [ -n "$ctb_tls_cert" ]; then
			ctb_cacert_file="$(mktemp)"
			chmod 600 "$ctb_cacert_file"
			printf '%s\n' "$ctb_tls_cert" > "$ctb_cacert_file"
		fi
		local client_ca_trimmed
		client_ca_trimmed="$(printf '%s' "$ctb_tls_client_ca" | tr -d ' \t\r\n')"

		if [ -n "$ctb_domain_name" ]; then
			ctb_display_url="https://${ctb_domain_name}:${ctb_web_port}"
			# Try normal DNS HTTPS first so servers behind a CDN (e.g. Cloudflare Origin CA
			# and/or Authenticated Origin Pulls mTLS) validate cleanly via the public edge CA.
			ctb_strategies+=("public_https")
			if [ -z "$client_ca_trimmed" ]; then
				# When client-cert mTLS is not required by the origin listener, also allow
				# direct loopback/bind-IP connections pinned to pc_settings tls_certificate
				# or the system CA store (for local VMs, LAN hosts, or pre-DNS cutovers).
				if [ -n "$ctb_cacert_file" ]; then
					ctb_strategies+=("resolve_cacert")
				fi
				ctb_strategies+=("resolve_systemca")
			fi
		else
			ctb_display_url="https://${ctb_connect_ip}:${ctb_web_port}"
			if [ -n "$ctb_cacert_file" ]; then
				ctb_strategies+=("ip_cacert")
			fi
			ctb_strategies+=("ip_systemca")
		fi
	fi
}

ctb_build_curl_target() {
	local strategy="$1"
	ctb_curl_extra_args=()
	case "$strategy" in
		direct_http)
			ctb_target_url="http://${ctb_connect_ip}:${ctb_web_port}"
			;;
		public_https)
			ctb_target_url="https://${ctb_domain_name}:${ctb_web_port}"
			;;
		resolve_cacert)
			ctb_target_url="https://${ctb_domain_name}:${ctb_web_port}"
			ctb_curl_extra_args=(--cacert "$ctb_cacert_file" --resolve "${ctb_domain_name}:${ctb_web_port}:${ctb_connect_ip}")
			;;
		resolve_systemca)
			ctb_target_url="https://${ctb_domain_name}:${ctb_web_port}"
			ctb_curl_extra_args=(--resolve "${ctb_domain_name}:${ctb_web_port}:${ctb_connect_ip}")
			;;
		ip_cacert)
			ctb_target_url="https://${ctb_connect_ip}:${ctb_web_port}"
			ctb_curl_extra_args=(--cacert "$ctb_cacert_file")
			;;
		ip_systemca)
			ctb_target_url="https://${ctb_connect_ip}:${ctb_web_port}"
			;;
	esac
}

ctb_poll_update_status() {
	local srv_user="$1"
	local expected_version="$2"
	local max_attempts="$3"
	local ctb_bin="/home/${srv_user}/deploy/ctoolbox"

	ctb_selected_strategy=""
	ctb_last_poll_diag="no probe attempts run"
	local attempt strategy err_file curl_rc response curl_err reported_version
	err_file="$(mktemp)"

	for ((attempt = 1; attempt <= max_attempts; attempt++)); do
		for strategy in "${ctb_strategies[@]}"; do
			ctb_build_curl_target "$strategy"
			curl_rc=0
			response=$(curl -fsS --connect-timeout 5 --max-time 10 \
				-H 'Cache-Control: no-cache' \
				${ctb_curl_extra_args[@]+"${ctb_curl_extra_args[@]}"} \
				"${ctb_target_url}/api/update-status?_=$(date +%s)-${attempt}" \
				2>"$err_file") || curl_rc=$?
			if [ "$curl_rc" -eq 0 ] && [ -n "$response" ]; then
				if [ -z "$expected_version" ]; then
					ctb_selected_strategy="$strategy"
					rm "$err_file"
					return 0
				fi
				reported_version=$(printf '%s' "$response" | "$ctb_bin" jq -r '.server_version // empty' 2>/dev/null || true)
				if [ "$reported_version" = "$expected_version" ]; then
					ctb_selected_strategy="$strategy"
					rm "$err_file"
					return 0
				fi
				ctb_last_poll_diag="strategy=${strategy} (${ctb_target_url}) reported server_version='${reported_version}' (expected '${expected_version}')"
			else
				curl_err="$(tr '\n' ' ' < "$err_file" || true)"
				ctb_last_poll_diag="strategy=${strategy} (${ctb_target_url}) curl exit ${curl_rc}: ${curl_err}"
			fi
		done
		if [ "$attempt" -lt "$max_attempts" ]; then
			sleep 1
		fi
	done

	rm "$err_file"
	return 1
}

ctb_unlock_global_user_from_stdin() {
	local srv_user="$1"
	local wait_responsive="$2"
	local context_label="$3"
	local payload
	payload="$(cat)"

	ctb_init_endpoint_strategies "$srv_user"

	local poll_attempts=10
	if [ "$wait_responsive" = "1" ]; then
		poll_attempts=60
	fi

	if ! ctb_poll_update_status "$srv_user" "" "$poll_attempts"; then
		unset payload
		echo "Error: Server did not become responsive on ${ctb_display_url} within ${poll_attempts}s (${context_label}). Last probe: ${ctb_last_poll_diag}" >&2
		return 1
	fi

	local ordered_strategies=()
	if [ -n "$ctb_selected_strategy" ]; then
		ordered_strategies+=("$ctb_selected_strategy")
	fi
	local s
	for s in "${ctb_strategies[@]}"; do
		if [ "$s" != "$ctb_selected_strategy" ]; then
			ordered_strategies+=("$s")
		fi
	done

	local token_dir="/home/${srv_user}/.local/share/collectivetoolbox"
	local token_file="${token_dir}/setup_token"
	mkdir -p "$token_dir"
	ctb_token_file_cleanup="$token_file"

	local resp_file err_file http_code="" response="" curl_err="" setup_token
	resp_file="$(mktemp)"
	err_file="$(mktemp)"

	for s in "${ordered_strategies[@]}"; do
		if [ -f "$token_file" ]; then
			rm "$token_file"
		fi
		setup_token=$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')
		printf '%s\n' "$setup_token" > "$token_file"
		chmod 600 "$token_file"

		ctb_build_curl_target "$s"
		http_code=$(printf '%s' "$payload" | curl -sS --connect-timeout 5 --max-time 15 \
			-o "$resp_file" -w '%{http_code}' \
			${ctb_curl_extra_args[@]+"${ctb_curl_extra_args[@]}"} \
			-X POST \
			-H 'Content-Type: application/json' \
			-H "X-Ctb-Setup-Token: $setup_token" \
			--data-binary @- \
			"${ctb_target_url}/api/sync/setup-global-user" \
			2>"$err_file" || true)

		if [ -n "$http_code" ] && [ "$http_code" != "000" ]; then
			break
		fi
	done

	unset payload
	response="$(cat "$resp_file" 2>/dev/null || true)"
	curl_err="$(tr '\n' ' ' < "$err_file" 2>/dev/null || true)"
	rm "$resp_file" "$err_file"

	if [ -f "$token_file" ]; then
		rm "$token_file"
	fi
	ctb_token_file_cleanup=""

	if [ "$http_code" = "200" ] && printf '%s' "$response" | grep -q '"success":true'; then
		return 0
	fi

	echo "Global user setup failed (${context_label}, HTTP ${http_code:-error}): ${response}${curl_err:+ [curl: $curl_err]}" >&2
	return 1
}
REMOTE_HTTP_HELPERS_EOF
