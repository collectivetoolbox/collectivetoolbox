;; SPDX-License-Identifier: AGPL-3.0-or-later
;;
;; This file is part of Collective Toolbox, a database and document workspace and utilities.
;; Copyright (C) 2026 Collective Toolbox Developers
;; Contact: info@collectivetoolbox.com
;;
;; This program is free software: you can redistribute it and/or modify it under
;; the terms of the GNU Affero General Public License as published by the Free
;; Software Foundation, either version 3 of the License, or (at your option) any
;; later version.
;;
;; This program is distributed in the hope that it will be useful, but WITHOUT ANY
;; WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
;; A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
;;
;; You should have received a copy of the GNU Affero General Public License along
;; with this program.  If not, see <https://www.gnu.org/licenses/>.

;; Minimal Stage 0 bootstrap stub for Dc 1936 ("Dc document execution kernel").
;;
;; 1. Fast path (0 bytes or semantic `Dc 1968`..`Dc 1969` `DcResourceLimitsRecord`):
;;    Validates `accounting_version in {2, 3}`, `compute_quota > 0`, `logical_memory_pages > 0`,
;;    and fails closed on unknown or duplicate limit clauses in one step, echoing the canonical
;;    semantic `Dc 1968`..`Dc 1969` record to the output mailbox.
;; 2. Full-source cold-boot path (any Dc document or `Dc 1943`..`Dc 1944` `WasmReplayLog`):
;;    Upgrades any legacy `DcMixed2` (`0, 2, 3`) binary frame tags to `DcMixed3` (`0x80, 0x82, 0x83`)
;;    in O(1) without Base64 expansion, resolves Stage 0 `f1683` and `f1680` from the System graph,
;;    compiles Stage 1 `f1684` and `f1681` from unlowered source, bundles and compiles the StageR 3
;;    nested supervisor kernel (`std/runtime/kernel_entry::kernelEntryDcmm`), and delegates execution
;;    via `Dc 1940` (`Execute pure WASM program`) preserving native `DcMM` binary sections at 1.0x size.
;;
;; Note: Bump arena (`$alloc` / `$buf_*`) and 128-bit `DcTF` codec helpers (`$encode_dctf_u128` /
;; `$decode_dctf_one`) are adapted from `f1683_bundle_stage1_for_wasm.wat`.
(module
  (memory (export "memory") 1)

  ;; Linear-memory mailbox header offsets (bytes 0..16)
  (const $MB_IN_PTR  0)
  (const $MB_IN_LEN  4)
  (const $MB_OUT_PTR 8)
  (const $MB_OUT_LEN 12)

  ;; Canonical global Dc IDs (`u64`) for Stage 0 -> Stage 1 -> Stage 2 cold-boot
  (const $DC_BEGIN_NUMBER          1114118) ;; Dc 6
  (const $DC_END_NUMBER            1114119) ;; Dc 7
  (const $DC_BASE64_START          1114239) ;; Dc 127
  (const $DC_BASE64_END            1114302) ;; Dc 190
  (const $DC_START_ENCAP_BINARY    1114315) ;; Dc 203
  (const $DC_END_ENCAP_BINARY      1114316) ;; Dc 204
  (const $DC_ESCAPE                1114367) ;; Dc 255
  (const $DC_BEGIN_LITERAL         1114372) ;; Dc 260
  (const $DC_END_LITERAL           1114373) ;; Dc 261
  (const $DC_BEGIN_TYPE_DEF        1114374) ;; Dc 262
  (const $DC_END_TYPE_DEF          1114375) ;; Dc 263
  (const $DC_TYPE_STRING           1114376) ;; Dc 264
  (const $DC_BEGIN_IDENT           1114382) ;; Dc 270
  (const $DC_END_IDENT             1114383) ;; Dc 271
  (const $DC_OPT_ABSENT            1114428) ;; Dc 316
  (const $DC_BOOL_FALSE            1114630) ;; Dc 518
  (const $DC_BEGIN_ERROR_RECORD    1114664) ;; Dc 552
  (const $DC_DECOMP                1114683) ;; Dc 571
  (const $DC_HAS_A                 1114696) ;; Dc 584
  (const $DC_WILDCARD              1114712) ;; Dc 600
  (const $DC_HAS_VALUE             1114722) ;; Dc 610
  (const $DC_CANONICAL_DECOMP      1114723) ;; Dc 611
  (const $DC_SEMANTIC_DECOMP       1114726) ;; Dc 614
  (const $DC_BEGIN_NODE_DEF        1114729) ;; Dc 617
  (const $DC_END_NODE_DEF          1114730) ;; Dc 618
  (const $DC_BEGIN_WASM_PROG       1116039) ;; Dc 1927
  (const $DC_END_WASM_PROG         1116040) ;; Dc 1928
  (const $DC_MINIMAL_QUERY         1116051) ;; Dc 1939
  (const $DC_EXEC_PURE_WASM        1116052) ;; Dc 1940
  (const $DC_RAW_SYSTEM_QUERY      1116073) ;; Dc 1961
  (const $DC_BEGIN_RESOURCE_LIMITS 1116080) ;; Dc 1968
  (const $DC_END_RESOURCE_LIMITS   1116081) ;; Dc 1969
  (const $DC_LIMIT_ACCOUNTING_VER  1116082) ;; Dc 1970
  (const $DC_LIMIT_COMPUTE_QUOTA   1116083) ;; Dc 1971
  (const $DC_LIMIT_LOGICAL_MEM     1116084) ;; Dc 1972
  (const $DC_LIMIT_PHYSICAL_MEM    1116085) ;; Dc 1973
  (const $DC_LIMIT_LOGICAL_TABLE   1116086) ;; Dc 1974
  (const $DC_LIMIT_PHYSICAL_TABLE  1116087) ;; Dc 1975
  (const $DC_LIMIT_STEP_OUT        1116088) ;; Dc 1976
  (const $DC_LIMIT_SESSION_OUT     1116089) ;; Dc 1977
  (const $DC_LIMIT_CAP_PAYLOAD     1116090) ;; Dc 1978
  (const $DC_LIMIT_TRACE_BYTES     1116091) ;; Dc 1979
  (const $DC_BEGIN_MODULE          1116304) ;; Dc 2192
  (const $DC_END_MODULE            1116305) ;; Dc 2193
  (const $DC_TYPED_VALUE_REF       1116314) ;; Dc 2202
  (const $DC_BEGIN_ROUTINE_DECL    1116315) ;; Dc 2203
  (const $DC_END_ROUTINE_DECL      1116316) ;; Dc 2204
  (const $DC_ROUTINE_PARAM         1116317) ;; Dc 2205
  (const $DC_BEGIN_ROUTINE_CALL    1116323) ;; Dc 2211
  (const $DC_END_ROUTINE_CALL      1116324) ;; Dc 2212
  (const $DC_QUOTE_ATOM            1116351) ;; Dc 2239
  (const $DC_STAGEL_LIST_TYPE      1116688) ;; Dc 2576
  (const $FMT_REGION_START         2228224) ;; f0
  (const $FMT_REGION_END           3342335) ;; f_max
  (const $FMT_INTEGER              2228423) ;; f199
  (const $FMT_U8                   2228427) ;; f203
  (const $FMT_STAGEL3_TO_WASM      2229904) ;; f1680
  (const $FMT_STAGER3_TO_STAGEL3   2229905) ;; f1681
  (const $FMT_BUNDLE_STAGE1        2229907) ;; f1683
  (const $FMT_BUNDLE_STAGER_BOOT   2229908) ;; f1684
  (const $SYS_REGION_START         8589934592)
  (const $SYS_REGION_END           17179869183)
  (const $KERNEL_ENTRY_DCMM_ID     8590071796) ;; std/runtime/kernel_entry::kernelEntryDcmm (l8590071796)

  (global $__heap_ptr (export "__heap_ptr") (mut i32) (i32.const 512))
  (global $ret_tok    (mut i64) (i64.const 0))
  (global $ret_tok_hi (mut i64) (i64.const 0))

  (func $__ctb_capability_yield (export "__ctb_capability_yield")
    (nop))

  (func $alloc (param $bytes i32) (result i32)
    (local $aligned i32)
    (local $res     i32)
    (local $need    i32)
    (local $cap     i32)
    (local $pages   i32)
    (when (i32.le_s $bytes 0) (set $bytes 8))
    (set $aligned (i32.and (i32.add $bytes 7) -8))
    (set $res $__heap_ptr)
    (when (i32.lt_u $res 512) (set $res 512))
    (set $res (i32.and (i32.add $res 7) -8))
    (set $need (i32.add $res $aligned))
    (when (i32.lt_u $need $res) (unreachable))
    (set $cap (i32.shl (memory.size) 16))
    (when (i32.gt_u $need $cap)
      (set $pages (i32.shr_u (i32.add (i32.sub $need $cap) 65535) 16))
      (when (i32.eq (memory.grow $pages) -1) (unreachable)))
    (global.set $__heap_ptr $need)
    (memory.fill $res 0 $aligned)
    (get $res))

  (func $buf_new (param $cap i32) (result i32)
    (local $b i32)
    (when (i32.lt_s $cap 16) (set $cap 16))
    (set $b (call $alloc 16))
    (i32.store $b (call $alloc $cap))
    (i32.store offset=4 $b 0)
    (i32.store offset=8 $b $cap)
    (get $b))

  (func $buf_reserve (param $b i32) (param $add i32)
    (local $len     i32)
    (local $cap     i32)
    (local $need    i32)
    (local $new_cap i32)
    (local $new_ptr i32)
    (set $len (i32.load offset=4 $b))
    (set $cap (i32.load offset=8 $b))
    (set $need (i32.add $len $add))
    (when (i32.lt_u $need $len) (unreachable))
    (when (i32.le_u $need $cap) (return))
    (set $new_cap (i32.shl $cap 1))
    (when (i32.lt_u $new_cap $need) (set $new_cap (i32.add $need 32)))
    (set $new_ptr (call $alloc $new_cap))
    (when (i32.gt_u $len 0)
      (memory.copy $new_ptr (i32.load $b) $len))
    (i32.store $b $new_ptr)
    (i32.store offset=8 $b $new_cap))

  (func $buf_push_u8 (param $b i32) (param $v i32)
    (local $len i32)
    (call $buf_reserve $b 1)
    (set $len (i32.load offset=4 $b))
    (i32.store8 (i32.add (i32.load $b) $len) $v)
    (i32.store offset=4 $b (i32.add $len 1)))

  (func $buf_push_bytes (param $b i32) (param $src i32) (param $slen i32)
    (local $len i32)
    (when (i32.le_s $slen 0) (return))
    (call $buf_reserve $b $slen)
    (set $len (i32.load offset=4 $b))
    (memory.copy (i32.add (i32.load $b) $len) $src $slen)
    (i32.store offset=4 $b (i32.add $len $slen)))

  (func $ret_eq_u64 (param $target i64) (result i32)
    (i32.and
      (i64.eqz $ret_tok_hi)
      (i64.eq $ret_tok $target)))

  (func $tok_is_sys_id (param $lo i64) (param $hi i64) (result i32)
    (when (i64.ne $hi (i64.const 0)) (return 0))
    (i32.and
      (i64.ge_u $lo (i64.const $SYS_REGION_START))
      (i64.le_u $lo (i64.const $SYS_REGION_END))))

  (func $encode_dctf_u128 (param $out_b i32) (param $lo i64) (param $hi i64)
    (local $cont_cnt  i32)
    (local $lead_pref i32)
    (local $top_sh    i32)
    (local $idx       i32)
    (local $sh        i32)
    (local $bits      i32)
    (local $k         i32)
    (local $top2      i32)
    (local $grp       i32)
    (when (i32.and (i64.eqz $hi) (i64.le_u $lo (i64.const 127)))
      (call $buf_push_u8 $out_b (i32.wrap_i64 $lo))
      (return))
    (when (i32.and (i64.eqz $hi) (i64.le_u $lo (i64.const 68719476735)))
      (if (i64.le_u $lo (i64.const 2047))
        (then (set $cont_cnt 1) (set $lead_pref 192))
        (else
          (if (i64.le_u $lo (i64.const 65535))
            (then (set $cont_cnt 2) (set $lead_pref 224))
            (else
              (if (i64.le_u $lo (i64.const 2097151))
                (then (set $cont_cnt 3) (set $lead_pref 240))
                (else
                  (if (i64.le_u $lo (i64.const 67108863))
                    (then (set $cont_cnt 4) (set $lead_pref 248))
                    (else
                      (if (i64.le_u $lo (i64.const 2147483647))
                        (then (set $cont_cnt 5) (set $lead_pref 252))
                        (else (set $cont_cnt 6) (set $lead_pref 254)))))))))))
      (set $top_sh (i32.mul $cont_cnt 6))
      (call $buf_push_u8
        $out_b
        (i32.or $lead_pref (i32.wrap_i64 (i64.shr_u $lo (i64.extend_i32_u $top_sh)))))
      (set $idx 0)
      (block $cdone
        (loop $clp
          (br_if $cdone (i32.ge_u $idx $cont_cnt))
          (set $sh (i32.mul (i32.sub (i32.sub $cont_cnt 1) $idx) 6))
          (call $buf_push_u8
            $out_b
            (i32.or 128 (i32.and (i32.wrap_i64 (i64.shr_u $lo (i64.extend_i32_u $sh))) 63)))
          (set $idx (i32.add $idx 1))
          (br $clp)))
      (return))
    (if (i64.ne $hi (i64.const 0))
      (then (set $bits (i32.sub 128 (i32.wrap_i64 (i64.clz $hi)))))
      (else (set $bits (i32.sub 64 (i32.wrap_i64 (i64.clz $lo))))))
    (if (i32.le_u $bits 38)
      (then (set $k 0))
      (else (set $k (i32.div_u (i32.add (i32.sub $bits 38) 5) 6))))
    (set $cont_cnt (i32.add $k 6))
    (set $top_sh (i32.mul $cont_cnt 6))
    (if (i32.lt_u $top_sh 64)
      (then
        (set $top2
          (i32.and
            (i32.wrap_i64
              (i64.or
                (i64.shr_u $lo (i64.extend_i32_u $top_sh))
                (i64.shl $hi (i64.extend_i32_u (i32.sub 64 $top_sh)))))
            3)))
      (else
        (if (i32.lt_u $top_sh 128)
          (then
            (set $top2
              (i32.and
                (i32.wrap_i64 (i64.shr_u $hi (i64.extend_i32_u (i32.sub $top_sh 64))))
                3)))
          (else (set $top2 0)))))
    (call $buf_push_u8 $out_b 255)
    (call $buf_push_u8 $out_b (i32.or 128 (i32.or (i32.shl $k 2) $top2)))
    (set $idx 0)
    (block $xdone
      (loop $xlp
        (br_if $xdone (i32.ge_u $idx $cont_cnt))
        (set $sh (i32.mul (i32.sub (i32.sub $cont_cnt 1) $idx) 6))
        (if (i32.lt_u $sh 64)
          (then
            (if (i32.eqz $sh)
              (then (set $grp (i32.and (i32.wrap_i64 $lo) 63)))
              (else
                (set $grp
                  (i32.and
                    (i32.wrap_i64
                      (i64.or
                        (i64.shr_u $lo (i64.extend_i32_u $sh))
                        (i64.shl $hi (i64.extend_i32_u (i32.sub 64 $sh)))))
                    63)))))
          (else
            (set $grp
              (i32.and
                (i32.wrap_i64 (i64.shr_u $hi (i64.extend_i32_u (i32.sub $sh 64))))
                63))))
        (call $buf_push_u8 $out_b (i32.or 128 $grp))
        (set $idx (i32.add $idx 1))
        (br $xlp))))

  (func $encode_dctf_u64 (param $out_b i32) (param $lo i64)
    (call $encode_dctf_u128 $out_b $lo (i64.const 0)))

  (func $decode_dctf_one (param $ptr i32) (param $end i32) (result i32)
    (local $b0     i32)
    (local $b1     i32)
    (local $b2     i32)
    (local $k      i32)
    (local $len    i32)
    (local $idx    i32)
    (local $cont   i32)
    (local $lo     i64)
    (local $hi     i64)
    (local $min_lo i64)
    (when (i32.ge_u $ptr $end) (return 0))
    (set $b0 (i32.load8_u $ptr))
    (when (i32.lt_u $b0 128)
      (global.set $ret_tok (i64.extend_i32_u $b0))
      (global.set $ret_tok_hi (i64.const 0))
      (return 1))
    (when (i32.lt_u $b0 194) (return 0))
    (when (i32.eq $b0 255)
      (when (i32.gt_u (i32.add $ptr 2) $end) (return 0))
      (set $b1 (i32.load8_u offset=1 $ptr))
      (when (i32.ne (i32.and $b1 192) 128) (return 0))
      (set $k (i32.and (i32.shr_u $b1 2) 15))
      (set $len (i32.add 8 $k))
      (when (i32.gt_u (i32.add $ptr $len) $end) (return 0))
      (set $b2 (i32.load8_u offset=2 $ptr))
      (if (i32.eqz $k)
        (then (when (i32.eqz (i32.and $b1 3)) (return 0)))
        (else
          (when
            (i32.and (i32.eqz (i32.and $b1 3)) (i32.eqz (i32.and $b2 60)))
            (return 0))))
      (set $lo (i64.extend_i32_u (i32.and $b1 3)))
      (set $hi (i64.const 0))
      (set $idx 2)
      (block $xdone
        (loop $xlp
          (br_if $xdone (i32.ge_u $idx $len))
          (set $cont (i32.load8_u (i32.add $ptr $idx)))
          (when (i32.ne (i32.and $cont 192) 128) (return 0))
          (set $hi (i64.or (i64.shl $hi (i64.const 6)) (i64.shr_u $lo (i64.const 58))))
          (set $lo (i64.or (i64.shl $lo (i64.const 6)) (i64.extend_i32_u (i32.and $cont 63))))
          (set $idx (i32.add $idx 1))
          (br $xlp)))
      (global.set $ret_tok $lo)
      (global.set $ret_tok_hi $hi)
      (return $len))
    (if (i32.eq (i32.and $b0 224) 192)
      (then
        (set $len 2)
        (set $lo (i64.extend_i32_u (i32.and $b0 31)))
        (set $min_lo (i64.const 128)))
      (else
        (if (i32.eq (i32.and $b0 240) 224)
          (then
            (set $len 3)
            (set $lo (i64.extend_i32_u (i32.and $b0 15)))
            (set $min_lo (i64.const 2048)))
          (else
            (if (i32.eq (i32.and $b0 248) 240)
              (then
                (set $len 4)
                (set $lo (i64.extend_i32_u (i32.and $b0 7)))
                (set $min_lo (i64.const 65536)))
              (else
                (if (i32.eq (i32.and $b0 252) 248)
                  (then
                    (set $len 5)
                    (set $lo (i64.extend_i32_u (i32.and $b0 3)))
                    (set $min_lo (i64.const 2097152)))
                  (else
                    (if (i32.eq (i32.and $b0 254) 252)
                      (then
                        (set $len 6)
                        (set $lo (i64.extend_i32_u (i32.and $b0 1)))
                        (set $min_lo (i64.const 67108864)))
                      (else
                        (set $len 7)
                        (set $lo (i64.const 0))
                        (set $min_lo (i64.const 2147483648))))))))))))
    (when (i32.gt_u (i32.add $ptr $len) $end) (return 0))
    (set $idx 1)
    (block $cdone
      (loop $clp
        (br_if $cdone (i32.ge_u $idx $len))
        (set $cont (i32.load8_u (i32.add $ptr $idx)))
        (when (i32.ne (i32.and $cont 192) 128) (return 0))
        (set $lo (i64.or (i64.shl $lo (i64.const 6)) (i64.extend_i32_u (i32.and $cont 63))))
        (set $idx (i32.add $idx 1))
        (br $clp)))
    (when (i64.lt_u $lo $min_lo) (return 0))
    (global.set $ret_tok $lo)
    (global.set $ret_tok_hi (i64.const 0))
    (get $len))

  ;; Invokes a host capability with `$req_b` and copies the response into a fresh `$buf`.
  (func $call_cap (param $req_b i32) (result i32)
    (local $rptr i32)
    (local $rlen i32)
    (local $end  i32)
    (local $out  i32)
    (i32.store $MB_OUT_PTR (i32.load $req_b))
    (i32.store $MB_OUT_LEN (i32.load offset=4 $req_b))
    (call $__ctb_capability_yield)
    (set $rptr (i32.load $MB_IN_PTR))
    (set $rlen (i32.load $MB_IN_LEN))
    (set $end (i32.and (i32.add (i32.add $rptr $rlen) 7) -8))
    (when (i32.gt_u $end $__heap_ptr)
      (global.set $__heap_ptr $end))
    (set $out (call $buf_new (i32.add $rlen 16)))
    (call $buf_push_bytes $out $rptr $rlen)
    (get $out))

  ;; Returns the last System-block node ID (`l<id>`) in `$resp_b`, or `0` if none.
  (func $try_last_sys_id_in_buf (param $resp_b i32) (result i64)
    (local $p    i32)
    (local $end  i32)
    (local $step i32)
    (local $last i64)
    (set $p (i32.load $resp_b))
    (set $end (i32.add $p (i32.load offset=4 $resp_b)))
    (set $last (i64.const 0))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $p $end))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (when (call $tok_is_sys_id $ret_tok $ret_tok_hi)
          (set $last $ret_tok))
        (br $lp)))
    (get $last))

  ;; Returns the last System-block node ID (`l<id>`) in `$resp_b` (traps if none).
  (func $last_sys_id_in_buf (param $resp_b i32) (result i64)
    (local $last i64)
    (set $last (call $try_last_sys_id_in_buf $resp_b))
    (when (i64.eqz $last) (unreachable))
    (get $last))

  ;; Expands raw node `$node_id` via `Dc 1961` into `$out_b`, recursively expanding interned `l<id>` sub-nodes.
  (func $expand_wasm_node_into (param $out_b i32) (param $node_id i64) (param $depth i32)
    (local $req_b    i32)
    (local $resp_b   i32)
    (local $toks_b   i32)
    (local $p        i32)
    (local $end      i32)
    (local $step     i32)
    (local $tok      i64)
    (local $tok_hi   i64)
    (local $cnt      i32)
    (local $idx      i32)
    (local $start_i  i32)
    (local $end_i    i32)
    (local $slot     i32)
    (set $req_b (call $buf_new 48))
    (call $encode_dctf_u64 $req_b (i64.const $DC_RAW_SYSTEM_QUERY))
    (call $encode_dctf_u64 $req_b (i64.const $DC_BEGIN_NODE_DEF))
    (call $encode_dctf_u64 $req_b $node_id)
    (call $encode_dctf_u64 $req_b (i64.const $DC_WILDCARD))
    (call $encode_dctf_u64 $req_b (i64.const $DC_END_NODE_DEF))
    (set $resp_b (call $call_cap $req_b))
    (set $p (i32.load $resp_b))
    (set $end (i32.add $p (i32.load offset=4 $resp_b)))
    ;; Skip 4-token `[string]` literal header (`Dc 260 262 264 263`).
    (set $idx 0)
    (block $hdone
      (loop $hlp
        (br_if $hdone (i32.eq $idx 4))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (set $idx (i32.add $idx 1))
        (br $hlp)))
    ;; Unescape payload tokens up to closing `Dc 261` into `$toks_b` (16-byte `(lo, hi)` array).
    (set $toks_b (call $buf_new 512))
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $p $end))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (set $tok $ret_tok)
        (set $tok_hi $ret_tok_hi)
        (br_if $pdone (call $ret_eq_u64 (i64.const $DC_END_LITERAL)))
        (when (call $ret_eq_u64 (i64.const $DC_ESCAPE))
          (set $step (call $decode_dctf_one $p $end))
          (when (i32.eqz $step) (unreachable))
          (set $p (i32.add $p $step))
          (set $tok $ret_tok)
          (set $tok_hi $ret_tok_hi))
        (call $buf_reserve $toks_b 16)
        (set $slot (i32.add (i32.load $toks_b) (i32.load offset=4 $toks_b)))
        (i64.store align=1 $slot $tok)
        (i64.store align=1 offset=8 $slot $tok_hi)
        (i32.store offset=4 $toks_b (i32.add (i32.load offset=4 $toks_b) 16))
        (br $plp)))
    (set $cnt (i32.shr_u (i32.load offset=4 $toks_b) 4))
    (set $start_i 0)
    (set $end_i $cnt)
    (when
      (i32.and
        (i32.gt_u $depth 0)
        (i32.and
          (i32.ge_u $cnt 2)
          (i32.and
            (i32.and
              (i64.eqz (i64.load align=1 offset=8 (i32.load $toks_b)))
              (i64.eq (i64.load align=1 (i32.load $toks_b)) (i64.const $DC_BEGIN_WASM_PROG)))
            (i32.and
              (i64.eqz (i64.load align=1 offset=8 (i32.add (i32.load $toks_b) (i32.shl (i32.sub $cnt 1) 4))))
              (i64.eq
                (i64.load align=1 (i32.add (i32.load $toks_b) (i32.shl (i32.sub $cnt 1) 4)))
                (i64.const $DC_END_WASM_PROG))))))
      (set $start_i 1)
      (set $end_i (i32.sub $cnt 1)))
    (set $idx $start_i)
    (block $edone
      (loop $elp
        (br_if $edone (i32.ge_u $idx $end_i))
        (set $slot (i32.add (i32.load $toks_b) (i32.shl $idx 4)))
        (set $tok (i64.load align=1 $slot))
        (set $tok_hi (i64.load align=1 offset=8 $slot))
        (set $idx (i32.add $idx 1))
        (if (i32.and (i64.eqz $tok_hi) (i64.eq $tok (i64.const $DC_QUOTE_ATOM)))
          (then
            (call $encode_dctf_u128 $out_b $tok $tok_hi)
            (when (i32.lt_u $idx $end_i)
              (set $slot (i32.add (i32.load $toks_b) (i32.shl $idx 4)))
              (set $tok (i64.load align=1 $slot))
              (set $tok_hi (i64.load align=1 offset=8 $slot))
              (set $idx (i32.add $idx 1))
              (call $encode_dctf_u128 $out_b $tok $tok_hi)))
          (else
            (if (call $tok_is_sys_id $tok $tok_hi)
              (then (call $expand_wasm_node_into $out_b $tok (i32.add $depth 1)))
              (else (call $encode_dctf_u128 $out_b $tok $tok_hi)))))
        (br $elp))))

  ;; Queries active `has_a` node ID for `($subj, $pred)` via `Dc 1939`, or `0` if absent.
  (func $query_active_has_a_id (param $subj i64) (param $pred i64) (result i64)
    (local $req_b i32)
    (set $req_b (call $buf_new 48))
    (call $encode_dctf_u64 $req_b (i64.const $DC_MINIMAL_QUERY))
    (call $encode_dctf_u64 $req_b (i64.const $DC_HAS_A))
    (call $encode_dctf_u64 $req_b $subj)
    (call $encode_dctf_u64 $req_b $pred)
    (call $try_last_sys_id_in_buf (call $call_cap $req_b)))

  ;; Resolves and expands the active Stage 0 `.WASM` program of `$subj` (`f1683` or `f1680`).
  (func $load_stage0_wasm (param $subj i64) (result i32)
    (local $req_b    i32)
    (local $has_a_id i64)
    (local $wasm_id  i64)
    (local $wasm_b   i32)
    (set $has_a_id (call $query_active_has_a_id $subj (i64.const $DC_CANONICAL_DECOMP)))
    (when (i64.eqz $has_a_id)
      (set $has_a_id (call $query_active_has_a_id $subj (i64.const $DC_DECOMP))))
    (when (i64.eqz $has_a_id)
      (set $has_a_id (call $query_active_has_a_id $subj (i64.const $DC_SEMANTIC_DECOMP))))
    (when (i64.eqz $has_a_id) (unreachable))

    (set $req_b (call $buf_new 48))
    (call $encode_dctf_u64 $req_b (i64.const $DC_MINIMAL_QUERY))
    (call $encode_dctf_u64 $req_b (i64.const $DC_HAS_VALUE))
    (call $encode_dctf_u64 $req_b $has_a_id)
    (call $encode_dctf_u64 $req_b (i64.const $DC_WILDCARD))
    (set $wasm_id (call $last_sys_id_in_buf (call $call_cap $req_b)))

    (set $wasm_b (call $buf_new 4096))
    (call $expand_wasm_node_into $wasm_b $wasm_id 0)
    (get $wasm_b))

  ;; Reads low 32 bits of a 16-byte big-endian `u128` at `$ptr` (trapping if upper 96 bits != 0).
  (func $read_be_u128_u32 (param $ptr i32) (result i32)
    (when (i64.ne (i64.load align=1 $ptr) (i64.const 0)) (unreachable))
    (when (i32.ne (i32.load align=1 offset=8 $ptr) 0) (unreachable))
    (i32.or
      (i32.shl (i32.load8_u offset=12 $ptr) 24)
      (i32.or
        (i32.shl (i32.load8_u offset=13 $ptr) 16)
        (i32.or
          (i32.shl (i32.load8_u offset=14 $ptr) 8)
          (i32.load8_u offset=15 $ptr)))))

  ;; Encodes unsigned 64-bit integer `$val` as `[number: $val]` (`Dc 6 f199 <Base64 Dcs> Dc 7`).
  (func $encode_dc_num_u64 (param $out_b i32) (param $val i64)
    (local $sh i32)
    (call $encode_dctf_u64 $out_b (i64.const $DC_BEGIN_NUMBER))
    (call $encode_dctf_u64 $out_b (i64.const $FMT_INTEGER))
    (if (i64.eqz $val)
      (then (call $encode_dctf_u64 $out_b (i64.const $DC_BASE64_START)))
      (else
        (set $sh (i32.mul (i32.div_u (i32.sub 63 (i32.wrap_i64 (i64.clz $val))) 6) 6))
        (block $done
          (loop $lp
            (br_if $done (i32.lt_s $sh 0))
            (call $encode_dctf_u64
              $out_b
              (i64.add
                (i64.const $DC_BASE64_START)
                (i64.and (i64.shr_u $val (i64.extend_i32_u $sh)) (i64.const 63))))
            (set $sh (i32.sub $sh 6))
            (br $lp)))))
    (call $encode_dctf_u64 $out_b (i64.const $DC_END_NUMBER)))

  ;; Decodes a non-negative `[number:Natural0]` (`Dc 6 <fmt> <Base64 Dcs...> Dc 7`) starting
  ;; at `$p` (after `Dc 6` has already been decoded), storing the `u64` value in `$ret_tok`
  ;; and returning the byte offset immediately after `Dc 7` (trapping on invalid syntax or overflow).
  (func $decode_dc_num_u64_after_open (param $p i32) (param $end i32) (result i32)
    (local $step i32)
    (local $saw  i32)
    (local $acc  i64)
    (local $dig  i64)
    (set $step (call $decode_dctf_one $p $end))
    (when (i32.eqz $step) (unreachable))
    (when
      (i32.or
        (i64.ne $ret_tok_hi (i64.const 0))
        (i32.or
          (i64.lt_u $ret_tok (i64.const $FMT_REGION_START))
          (i64.gt_u $ret_tok (i64.const $FMT_REGION_END))))
      (unreachable))
    (set $p (i32.add $p $step))
    (set $saw 0)
    (set $acc (i64.const 0))
    (block $done
      (loop $lp
        (when (i32.ge_u $p $end) (unreachable))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (when (call $ret_eq_u64 (i64.const $DC_END_NUMBER))
          (when (i32.eqz $saw) (unreachable))
          (global.set $ret_tok $acc)
          (global.set $ret_tok_hi (i64.const 0))
          (return $p))
        (when
          (i32.or
            (i64.ne $ret_tok_hi (i64.const 0))
            (i32.or
              (i64.lt_u $ret_tok (i64.const $DC_BASE64_START))
              (i64.gt_u $ret_tok (i64.const $DC_BASE64_END))))
          (unreachable))
        (when (i64.gt_u $acc (i64.const 288230376151711743)) (unreachable))
        (set $dig (i64.sub $ret_tok (i64.const $DC_BASE64_START)))
        (set $acc (i64.or (i64.shl $acc (i64.const 6)) $dig))
        (set $saw 1)
        (br $lp)))
    (unreachable))

  ;; Synthesizes the canonical V3 default `Dc 1968..Dc 1969` semantic resource-limits record.
  (func $build_default_resource_limits_buf (result i32)
    (local $b i32)
    (set $b (call $buf_new 256))
    (call $encode_dctf_u64 $b (i64.const $DC_BEGIN_RESOURCE_LIMITS))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_ACCOUNTING_VER))
    (call $encode_dc_num_u64 $b (i64.const 3))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_COMPUTE_QUOTA))
    (call $encode_dc_num_u64 $b (i64.const 10000000))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_LOGICAL_MEM))
    (call $encode_dc_num_u64 $b (i64.const 256))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_PHYSICAL_MEM))
    (call $encode_dctf_u64 $b (i64.const $DC_OPT_ABSENT))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_LOGICAL_TABLE))
    (call $encode_dc_num_u64 $b (i64.const 65536))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_PHYSICAL_TABLE))
    (call $encode_dctf_u64 $b (i64.const $DC_OPT_ABSENT))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_STEP_OUT))
    (call $encode_dc_num_u64 $b (i64.const 4194304))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_SESSION_OUT))
    (call $encode_dc_num_u64 $b (i64.const 16777216))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_CAP_PAYLOAD))
    (call $encode_dc_num_u64 $b (i64.const 1048576))
    (call $encode_dctf_u64 $b (i64.const $DC_LIMIT_TRACE_BYTES))
    (call $encode_dc_num_u64 $b (i64.const 16777216))
    (call $encode_dctf_u64 $b (i64.const $DC_END_RESOURCE_LIMITS))
    (get $b))

  ;; Validates a `Dc 1968..Dc 1969` semantic resource-limits record at `[$src .. $src + $len)`,
  ;; failing closed (`unreachable`) on unknown/duplicate clauses, unsupported accounting version,
  ;; zero compute/memory quotas, unclosed container, or trailing tokens, and returns an echoed `$buf`.
  (func $validate_and_echo_resource_limits (param $src i32) (param $len i32) (result i32)
    (local $p         i32)
    (local $end       i32)
    (local $step      i32)
    (local $tag       i64)
    (local $bit       i32)
    (local $seen_mask i32)
    (local $val       i64)
    (local $out       i32)
    (set $p $src)
    (set $end (i32.add $src $len))
    (set $step (call $decode_dctf_one $p $end))
    (when (i32.eqz $step) (unreachable))
    (when (i32.eqz (call $ret_eq_u64 (i64.const $DC_BEGIN_RESOURCE_LIMITS))) (unreachable))
    (set $p (i32.add $p $step))
    (set $seen_mask 0)
    (block $done
      (loop $lp
        (when (i32.ge_u $p $end) (unreachable))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (when (call $ret_eq_u64 (i64.const $DC_END_RESOURCE_LIMITS))
          (br $done))
        (when (i64.ne $ret_tok_hi (i64.const 0)) (unreachable))
        (set $tag $ret_tok)
        (when
          (i32.or
            (i64.lt_u $tag (i64.const $DC_LIMIT_ACCOUNTING_VER))
            (i64.gt_u $tag (i64.const $DC_LIMIT_TRACE_BYTES)))
          (unreachable))
        (set $bit (i32.shl 1 (i32.wrap_i64 (i64.sub $tag (i64.const $DC_LIMIT_ACCOUNTING_VER)))))
        (when (i32.and $seen_mask $bit) (unreachable))
        (set $seen_mask (i32.or $seen_mask $bit))
        (when (i32.ge_u $p $end) (unreachable))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (if (i64.eq $tag (i64.const $DC_LIMIT_ACCOUNTING_VER))
          (then
            (when (i32.eqz (call $ret_eq_u64 (i64.const $DC_BEGIN_NUMBER))) (unreachable))
            (set $p (call $decode_dc_num_u64_after_open $p $end))
            (when (i32.and (i64.ne $ret_tok (i64.const 2)) (i64.ne $ret_tok (i64.const 3)))
              (unreachable)))
          (else
            (if (call $ret_eq_u64 (i64.const $DC_OPT_ABSENT))
              (then (nop))
              (else
                (when (i32.eqz (call $ret_eq_u64 (i64.const $DC_BEGIN_NUMBER))) (unreachable))
                (set $p (call $decode_dc_num_u64_after_open $p $end))
                (set $val $ret_tok)
                (when
                  (i32.and
                    (i64.eqz $val)
                    (i32.or
                      (i64.eq $tag (i64.const $DC_LIMIT_COMPUTE_QUOTA))
                      (i64.eq $tag (i64.const $DC_LIMIT_LOGICAL_MEM))))
                  (unreachable))))))
        (br $lp)))
    (when (i32.ne $p $end) (unreachable))
    (when (i32.ne (i32.and $seen_mask 7) 7) (unreachable))
    (set $out (call $buf_new (i32.add $len 16)))
    (call $buf_push_bytes $out $src $len)
    (get $out))

  ;; Inspects the byte at `$after_203` (immediately after an unescaped `Dc 203`).
  ;; If it begins a `DcMixed3` (`0x80, 0x82, 0x83`) or legacy `DcMixed2` (`0, 2, 3`)
  ;; binary encapsulation frame, validates its bounds against `$end` and returns the
  ;; byte length of the frame body after `Dc 203` (`> 0`); otherwise returns `0`.
  (func $try_raw_dcmm_frame_len (param $after_203 i32) (param $end i32) (result i32)
    (local $tb      i32)
    (local $tb_norm i32)
    (local $p       i32)
    (local $dlen    i32)
    (local $mlen    i32)
    (when (i32.ge_u $after_203 $end) (return 0))
    (set $tb (i32.load8_u $after_203))
    (set $tb_norm (i32.and $tb 127))
    (when
      (i32.eqz
        (i32.and
          (i32.or (i32.lt_u $tb 5) (i32.eq (i32.and $tb 192) 128))
          (i32.or (i32.eqz $tb_norm) (i32.or (i32.eq $tb_norm 2) (i32.eq $tb_norm 3)))))
      (return 0))
    (set $p (i32.add $after_203 1))
    (when (i32.gt_u (i32.add $p 16) $end) (unreachable))
    (set $dlen (call $read_be_u128_u32 $p))
    (set $p (i32.add $p 16))
    (when (i32.eq $tb_norm 2)
      (when (i32.gt_u (i32.add $p 16) $end) (unreachable))
      (set $mlen (call $read_be_u128_u32 $p))
      (set $p (i32.add $p 16))
      (when (i32.lt_u (i32.add $p $mlen) $p) (unreachable))
      (set $p (i32.add $p $mlen))
      (when (i32.gt_u $p $end) (unreachable)))
    (when (i32.eq $tb_norm 3)
      (when (i32.gt_u (i32.add $p 32) $end) (unreachable))
      (set $p (i32.add $p 32)))
    (when (i32.lt_u (i32.add $p $dlen) $p) (unreachable))
    (set $p (i32.add $p $dlen))
    (when (i32.gt_u $p $end) (unreachable))
    (i32.sub $p $after_203))

  ;; Copies `[$src .. $src + $len)` into a fresh `DcMixed3` `$buf` in O(1) per binary frame
  ;; with zero Base64 expansion, upgrading only legacy `DcMixed2` (`0, 2, 3`) tag bytes to
  ;; `DcMixed3` (`0x80, 0x82, 0x83`).
  (func $upgrade_dcmixed_to_dcmixed3 (param $src i32) (param $len i32) (result i32)
    (local $out     i32)
    (local $p       i32)
    (local $end     i32)
    (local $step    i32)
    (local $flen    i32)
    (local $escaped i32)
    (set $out (call $buf_new (i32.add $len 16)))
    (set $p $src)
    (set $end (i32.add $src $len))
    (set $escaped 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $p $end))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (if $escaped
          (then
            (set $escaped 0)
            (call $buf_push_bytes $out $p $step)
            (set $p (i32.add $p $step)))
          (else
            (if (call $ret_eq_u64 (i64.const $DC_ESCAPE))
              (then
                (set $escaped 1)
                (call $buf_push_bytes $out $p $step)
                (set $p (i32.add $p $step)))
              (else
                (if (call $ret_eq_u64 (i64.const $DC_START_ENCAP_BINARY))
                  (then
                    (set $flen (call $try_raw_dcmm_frame_len (i32.add $p $step) $end))
                    (if (i32.gt_u $flen 0)
                      (then
                        (call $buf_push_bytes $out $p $step)
                        (set $p (i32.add $p $step))
                        (call $buf_push_u8 $out (i32.or (i32.load8_u $p) 128))
                        (call $buf_push_bytes $out (i32.add $p 1) (i32.sub $flen 1))
                        (set $p (i32.add $p $flen)))
                      (else
                        (call $buf_push_bytes $out $p $step)
                        (set $p (i32.add $p $step)))))
                  (else
                    (call $buf_push_bytes $out $p $step)
                    (set $p (i32.add $p $step))))))))
        (br $lp)))
    (get $out))

  ;; Builds the 26-token StageL 3 `(l/u8 -> l/u8)` `step` entry module for `f1683`.
  (func $build_stage1_bytes_entry_mod (param $routine_dc i64) (result i32)
    (local $b i32)
    (set $b (call $buf_new 128))
    (call $encode_dctf_u64 $b (i64.const $DC_BEGIN_MODULE))
    (call $encode_dctf_u64 $b (i64.const $DC_OPT_ABSENT))
    (call $encode_dctf_u64 $b (i64.const $DC_BEGIN_ROUTINE_DECL))
    (call $encode_dctf_u64 $b (i64.const $DC_BOOL_FALSE))
    (call $encode_dctf_u64 $b (i64.const $DC_OPT_ABSENT))
    (call $encode_dctf_u64 $b (i64.const $DC_STAGEL_LIST_TYPE))
    (call $encode_dctf_u64 $b (i64.const $FMT_U8))
    (call $encode_dctf_u64 $b (i64.const $DC_BEGIN_IDENT))
    (call $buf_push_u8 $b 115) ;; 's'
    (call $buf_push_u8 $b 116) ;; 't'
    (call $buf_push_u8 $b 101) ;; 'e'
    (call $buf_push_u8 $b 112) ;; 'p'
    (call $encode_dctf_u64 $b (i64.const $DC_END_IDENT))
    (call $encode_dctf_u64 $b (i64.const $DC_ROUTINE_PARAM))
    (call $encode_dctf_u64 $b (i64.const $DC_STAGEL_LIST_TYPE))
    (call $encode_dctf_u64 $b (i64.const $FMT_U8))
    (call $encode_dctf_u64 $b (i64.const $DC_BEGIN_IDENT))
    (call $buf_push_u8 $b 105) ;; 'i'
    (call $buf_push_u8 $b 110) ;; 'n'
    (call $buf_push_u8 $b 112) ;; 'p'
    (call $buf_push_u8 $b 117) ;; 'u'
    (call $buf_push_u8 $b 116) ;; 't'
    (call $encode_dctf_u64 $b (i64.const $DC_END_IDENT))
    (call $encode_dctf_u64 $b (i64.const $DC_BEGIN_ROUTINE_CALL))
    (call $encode_dctf_u64 $b $routine_dc)
    (call $encode_dctf_u64 $b (i64.const $DC_TYPED_VALUE_REF))
    (call $encode_dctf_u64 $b (i64.const $DC_OPT_ABSENT))
    (call $encode_dctf_u64 $b (i64.const $DC_BEGIN_IDENT))
    (call $buf_push_u8 $b 105) ;; 'i'
    (call $buf_push_u8 $b 110) ;; 'n'
    (call $buf_push_u8 $b 112) ;; 'p'
    (call $buf_push_u8 $b 117) ;; 'u'
    (call $buf_push_u8 $b 116) ;; 't'
    (call $encode_dctf_u64 $b (i64.const $DC_END_IDENT))
    (call $encode_dctf_u64 $b (i64.const $DC_END_ROUTINE_CALL))
    (call $encode_dctf_u64 $b (i64.const $DC_END_ROUTINE_DECL))
    (call $encode_dctf_u64 $b (i64.const $DC_END_MODULE))
    (get $b))

  ;; Unwraps a `Dc 260 262 264 263 <Dc-255-escaped payload...> Dc 261` `[string]` literal
  ;; returned by `Dc 1940` (preserving embedded `DcMixed3` `0x80`/`0x82`/`0x83` binary frames
  ;; in O(1), or returning `$resp_b` unchanged on a `Dc 552` error record).
  (func $unwrap_dc_1940_resp (param $resp_b i32) (result i32)
    (local $p    i32)
    (local $end  i32)
    (local $step i32)
    (local $flen i32)
    (local $idx  i32)
    (local $out  i32)
    (set $p (i32.load $resp_b))
    (set $end (i32.add $p (i32.load offset=4 $resp_b)))
    (when (i32.eqz (call $decode_dctf_one $p $end)) (return $resp_b))
    (when (call $ret_eq_u64 (i64.const $DC_BEGIN_ERROR_RECORD)) (return $resp_b))
    (when (i32.eqz (call $ret_eq_u64 (i64.const $DC_BEGIN_LITERAL))) (return $resp_b))
    (set $idx 0)
    (block $hdone
      (loop $hlp
        (br_if $hdone (i32.eq $idx 4))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (set $idx (i32.add $idx 1))
        (br $hlp)))
    (set $out (call $buf_new (i32.add (i32.sub $end $p) 16)))
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $p $end))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (br_if $pdone (call $ret_eq_u64 (i64.const $DC_END_LITERAL)))
        (if (call $ret_eq_u64 (i64.const $DC_ESCAPE))
          (then
            (set $step (call $decode_dctf_one $p $end))
            (when (i32.eqz $step) (unreachable))
            (call $buf_push_bytes $out $p $step)
            (set $p (i32.add $p $step)))
          (else
            (if (call $ret_eq_u64 (i64.const $DC_START_ENCAP_BINARY))
              (then
                (set $flen (call $try_raw_dcmm_frame_len $p $end))
                (call $buf_push_bytes $out (i32.sub $p $step) (i32.add $step $flen))
                (set $p (i32.add $p $flen)))
              (else
                (call $buf_push_bytes $out (i32.sub $p $step) $step)))))
        (br $plp)))
    (get $out))

  ;; Executes pure `[wasm_program]` `$prog_b` on `DcMixed3` slice `[$in_ptr .. $in_ptr + $in_len)`
  ;; via `Dc 1940`, preserving embedded `0x80`/`0x82`/`0x83` binary frames inside `[string]` at 1.0x size.
  (func $exec_pure_wasm (param $prog_b i32) (param $in_ptr i32) (param $in_len i32) (result i32)
    (local $req_b i32)
    (local $p     i32)
    (local $end   i32)
    (local $step  i32)
    (local $flen  i32)
    (set $req_b (call $buf_new (i32.add (i32.load offset=4 $prog_b) (i32.add $in_len 128))))
    (call $encode_dctf_u64 $req_b (i64.const $DC_EXEC_PURE_WASM))
    (call $buf_push_bytes $req_b (i32.load $prog_b) (i32.load offset=4 $prog_b))
    (call $encode_dctf_u64 $req_b (i64.const $DC_BEGIN_LITERAL))
    (call $encode_dctf_u64 $req_b (i64.const $DC_BEGIN_TYPE_DEF))
    (call $encode_dctf_u64 $req_b (i64.const $DC_TYPE_STRING))
    (call $encode_dctf_u64 $req_b (i64.const $DC_END_TYPE_DEF))
    (set $p $in_ptr)
    (set $end (i32.add $in_ptr $in_len))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $p $end))
        (set $step (call $decode_dctf_one $p $end))
        (when (i32.eqz $step) (unreachable))
        (if (call $ret_eq_u64 (i64.const $DC_START_ENCAP_BINARY))
          (then
            (set $flen (call $try_raw_dcmm_frame_len (i32.add $p $step) $end))
            (if (i32.gt_u $flen 0)
              (then
                (call $buf_push_bytes $req_b $p (i32.add $step $flen))
                (set $p (i32.add $p (i32.add $step $flen))))
              (else
                (call $encode_dctf_u64 $req_b (i64.const $DC_ESCAPE))
                (call $buf_push_bytes $req_b $p $step)
                (set $p (i32.add $p $step)))))
          (else
            (if
              (i32.or
                (call $ret_eq_u64 (i64.const $DC_ESCAPE))
                (i32.or
                  (call $ret_eq_u64 (i64.const $DC_END_LITERAL))
                  (call $ret_eq_u64 (i64.const $DC_QUOTE_ATOM))))
              (then (call $encode_dctf_u64 $req_b (i64.const $DC_ESCAPE))))
            (call $buf_push_bytes $req_b $p $step)
            (set $p (i32.add $p $step))))
        (br $lp)))
    (call $encode_dctf_u64 $req_b (i64.const $DC_END_LITERAL))
    (call $unwrap_dc_1940_resp (call $call_cap $req_b)))

  ;; Returns `1` iff `$resp_b` begins with `Dc 552` (`Begin error record`).
  (func $is_err_buf (param $resp_b i32) (result i32)
    (local $p   i32)
    (local $end i32)
    (set $p (i32.load $resp_b))
    (set $end (i32.add $p (i32.load offset=4 $resp_b)))
    (when (i32.eqz (call $decode_dctf_one $p $end)) (return 0))
    (call $ret_eq_u64 (i64.const $DC_BEGIN_ERROR_RECORD)))

  (func $write_out_buf (param $b i32) (result i32)
    (i32.store $MB_OUT_PTR (i32.load $b))
    (i32.store $MB_OUT_LEN (i32.load offset=4 $b))
    (i32.const 0))

  (func (export "step") (result i32)
    (local $orig_ptr    i32)
    (local $orig_len    i32)
    (local $in_end      i32)
    (local $in_copy     i32)
    (local $arg_b       i32)
    (local $f1683_wasm  i32)
    (local $f1680_wasm  i32)
    (local $f1684_sl3   i32)
    (local $f1684_wasm  i32)
    (local $f1681_sl3   i32)
    (local $f1681_wasm  i32)
    (local $kern_sr3    i32)
    (local $kern_sl3    i32)
    (local $kern_wasm   i32)
    (local $res_b       i32)

    (set $orig_ptr (i32.load $MB_IN_PTR))
    (set $orig_len (i32.load $MB_IN_LEN))
    (set $in_end (i32.add $orig_ptr $orig_len))
    (when (i32.lt_u $in_end $orig_ptr) (unreachable))
    (global.set $__heap_ptr (i32.and (i32.add $in_end 263) -8))

    ;; 1. Empty input fast path: synthesize canonical V3 semantic `Dc 1968..Dc 1969` resource limits.
    (when (i32.eqz $orig_len)
      (return (call $write_out_buf (call $build_default_resource_limits_buf))))

    ;; 2. Semantic `Dc 1968..Dc 1969` resource-limits validation fast path (1 step, fail-closed).
    (when
      (i32.and
        (i32.gt_u (call $decode_dctf_one $orig_ptr $in_end) 0)
        (call $ret_eq_u64 (i64.const $DC_BEGIN_RESOURCE_LIMITS)))
      (return
        (call $write_out_buf (call $validate_and_echo_resource_limits $orig_ptr $orig_len))))

    ;; 3. Full-source cold-boot path: preserve native `DcMixed3` binary sections at 1.0x size
    ;;    (upgrading only legacy `DcMixed2` 0/2/3 frame tags to `0x80/0x82/0x83`).
    (set $in_copy (call $upgrade_dcmixed_to_dcmixed3 $orig_ptr $orig_len))

    (set $f1683_wasm (call $load_stage0_wasm (i64.const $FMT_BUNDLE_STAGE1)))
    (set $f1680_wasm (call $load_stage0_wasm (i64.const $FMT_STAGEL3_TO_WASM)))

    ;; Bundle & compile Stage 1 `f1684` (`std/bootstrap_bundler.sl3`).
    (set $arg_b (call $build_stage1_bytes_entry_mod (i64.const $FMT_BUNDLE_STAGER_BOOT)))
    (set $f1684_sl3 (call $exec_pure_wasm $f1683_wasm (i32.load $arg_b) (i32.load offset=4 $arg_b)))
    (when (call $is_err_buf $f1684_sl3) (return (call $write_out_buf $f1684_sl3)))
    (set $f1684_wasm (call $exec_pure_wasm $f1680_wasm (i32.load $f1684_sl3) (i32.load offset=4 $f1684_sl3)))
    (when (call $is_err_buf $f1684_wasm) (return (call $write_out_buf $f1684_wasm)))

    ;; Bundle & compile Stage 1 `f1681` (`std/stager3_to_stagel3.sl3`).
    (set $arg_b (call $build_stage1_bytes_entry_mod (i64.const $FMT_STAGER3_TO_STAGEL3)))
    (set $f1681_sl3 (call $exec_pure_wasm $f1683_wasm (i32.load $arg_b) (i32.load offset=4 $arg_b)))
    (when (call $is_err_buf $f1681_sl3) (return (call $write_out_buf $f1681_sl3)))
    (set $f1681_wasm (call $exec_pure_wasm $f1680_wasm (i32.load $f1681_sl3) (i32.load offset=4 $f1681_sl3)))
    (when (call $is_err_buf $f1681_wasm) (return (call $write_out_buf $f1681_wasm)))

    ;; Bundle, lower, compile, and run `std/runtime/kernel_entry::kernelEntryDcmm` (`Dc 2576` `l/u8 -> l/u8`).
    (set $arg_b (call $buf_new 24))
    (call $encode_dctf_u64 $arg_b (i64.const $DC_STAGEL_LIST_TYPE))
    (call $encode_dctf_u64 $arg_b (i64.const $KERNEL_ENTRY_DCMM_ID))
    (set $kern_sr3 (call $exec_pure_wasm $f1684_wasm (i32.load $arg_b) (i32.load offset=4 $arg_b)))
    (when (call $is_err_buf $kern_sr3) (return (call $write_out_buf $kern_sr3)))
    (set $kern_sl3 (call $exec_pure_wasm $f1681_wasm (i32.load $kern_sr3) (i32.load offset=4 $kern_sr3)))
    (when (call $is_err_buf $kern_sl3) (return (call $write_out_buf $kern_sl3)))
    (set $kern_sl3 (call $exec_pure_wasm $f1683_wasm (i32.load $kern_sl3) (i32.load offset=4 $kern_sl3)))
    (when (call $is_err_buf $kern_sl3) (return (call $write_out_buf $kern_sl3)))
    (set $kern_wasm (call $exec_pure_wasm $f1680_wasm (i32.load $kern_sl3) (i32.load offset=4 $kern_sl3)))
    (when (call $is_err_buf $kern_wasm) (return (call $write_out_buf $kern_wasm)))

    (set $res_b (call $exec_pure_wasm $kern_wasm (i32.load $in_copy) (i32.load offset=4 $in_copy)))
    (call $write_out_buf $res_b)
  )
)
