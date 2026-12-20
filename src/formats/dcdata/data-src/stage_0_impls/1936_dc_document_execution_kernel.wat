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
;; 1. Fast path (0 bytes or 76-byte binary `DcWasmResourceLimits` snapshot):
;;    Validates `accounting_version in {2, 3}`, `compute_quota > 0`, and `call_depth > 0`
;;    in one step and writes the canonical 76-byte configuration record to the output mailbox.
;; 2. Full-source cold-boot path (any Dc document or `Dc 1943`..`Dc 1944` `WasmReplayLog`):
;;    Resolves Stage 0 `f1683` (`BundleStage1ForWasm`) and `f1680` (`StageL3ToWasm`) from the
;;    System graph via `Dc 1961` / `Dc 1939`, compiles Stage 1 `f1684` (`BundleStageRBootstrap`)
;;    and `f1681` (`StageR3ToStageL3`) from unlowered source, bundles and compiles the StageR 3
;;    nested supervisor kernel (`std/runtime/kernel_entry::kernelEntryDcs`, `l8590058664`), and
;;    delegates execution via `Dc 1940` (`Execute pure WASM program`).
;;
;; Note: Bump arena (`$alloc` / `$buf_*`) and `u64` `DcTF` codec helpers (`$encode_dctf_u64` /
;; `$decode_dctf_u64`) are adapted from `f1683_bundle_stage1_for_wasm.wat`.
(module
  (memory (export "memory") 1)

  ;; Linear-memory mailbox header offsets (bytes 0..16)
  (const $MB_IN_PTR  0)
  (const $MB_IN_LEN  4)
  (const $MB_OUT_PTR 8)
  (const $MB_OUT_LEN 12)

  ;; Scratch configuration buffer layout at byte offset 64 (76 bytes total)
  (const $CFG_BASE                 64)
  (const $CFG_LEN                  76)
  (const $CFG_VERSION              64)
  (const $CFG_COMPUTE_QUOTA_BUDGET 68)
  (const $CFG_CALL_DEPTH           76)
  (const $CFG_MAX_NODES            84)
  (const $CFG_MEMORY_PAGES         92)
  (const $CFG_WALL_TIME_MS         100)
  (const $CFG_IPC_QUOTA            108)
  (const $CFG_MAX_OUTPUT           116)
  (const $CFG_MAX_GRAPH_BYTES      124)
  (const $CFG_ARENA_CAP            132)

  ;; Canonical global Dc IDs (`u64`) for Stage 0 -> Stage 1 -> Stage 2 cold-boot
  (const $DC_BEGIN_NUMBER          1114118) ;; Dc 6
  (const $DC_END_NUMBER            1114119) ;; Dc 7
  (const $DC_BASE64_START          1114239) ;; Dc 127
  (const $DC_BASE64_PADDING        1114307) ;; Dc 195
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
  (const $FMT_INTEGER              2228423) ;; f199
  (const $FMT_U8                   2228427) ;; f203
  (const $FMT_STAGEL3_TO_WASM      2229904) ;; f1680
  (const $FMT_STAGER3_TO_STAGEL3   2229905) ;; f1681
  (const $FMT_BUNDLE_STAGE1        2229907) ;; f1683
  (const $FMT_BUNDLE_STAGER_BOOT   2229908) ;; f1684
  (const $SYS_REGION_START         8589934592)
  (const $SYS_REGION_END           17179869183)
  (const $KERNEL_ENTRY_DCS_ID      8590058664) ;; std/runtime/kernel_entry::kernelEntryDcs

  (global $__heap_ptr (export "__heap_ptr") (mut i32) (i32.const 512))
  (global $ret_tok    (mut i64) (i64.const 0))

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

  (func $encode_dctf_u64 (param $out_b i32) (param $lo i64)
    (local $cont_cnt  i32)
    (local $lead_pref i32)
    (local $top_sh    i32)
    (local $idx       i32)
    (local $sh        i32)
    (local $bits      i32)
    (local $k         i32)
    (local $top2      i32)
    (when (i64.le_u $lo (i64.const 127))
      (call $buf_push_u8 $out_b (i32.wrap_i64 $lo))
      (return))
    (when (i64.le_u $lo (i64.const 68719476735))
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
    (set $bits (i32.sub 64 (i32.wrap_i64 (i64.clz $lo))))
    (if (i32.le_u $bits 38)
      (then (set $k 0))
      (else (set $k (i32.div_u (i32.add (i32.sub $bits 38) 5) 6))))
    (set $cont_cnt (i32.add $k 6))
    (set $top_sh (i32.mul $cont_cnt 6))
    (if (i32.lt_u $top_sh 64)
      (then (set $top2 (i32.and (i32.wrap_i64 (i64.shr_u $lo (i64.extend_i32_u $top_sh))) 3)))
      (else (set $top2 0)))
    (call $buf_push_u8 $out_b 255)
    (call $buf_push_u8 $out_b (i32.or 128 (i32.or (i32.shl $k 2) $top2)))
    (set $idx 0)
    (block $xdone
      (loop $xlp
        (br_if $xdone (i32.ge_u $idx $cont_cnt))
        (set $sh (i32.mul (i32.sub (i32.sub $cont_cnt 1) $idx) 6))
        (call $buf_push_u8
          $out_b
          (i32.or 128 (i32.and (i32.wrap_i64 (i64.shr_u $lo (i64.extend_i32_u $sh))) 63)))
        (set $idx (i32.add $idx 1))
        (br $xlp))))

  (func $decode_dctf_u64 (param $ptr i32) (param $end i32) (result i32)
    (local $b0   i32)
    (local $b1   i32)
    (local $k    i32)
    (local $len  i32)
    (local $idx  i32)
    (local $cont i32)
    (local $lo   i64)
    (when (i32.ge_u $ptr $end) (return 0))
    (set $b0 (i32.load8_u $ptr))
    (when (i32.lt_u $b0 128)
      (global.set $ret_tok (i64.extend_i32_u $b0))
      (return 1))
    (when (i32.lt_u $b0 194) (return 0))
    (when (i32.eq $b0 255)
      (when (i32.gt_u (i32.add $ptr 2) $end) (return 0))
      (set $b1 (i32.load8_u offset=1 $ptr))
      (set $k (i32.and (i32.shr_u $b1 2) 15))
      (set $len (i32.add 8 $k))
      (when (i32.gt_u (i32.add $ptr $len) $end) (return 0))
      (set $lo (i64.extend_i32_u (i32.and $b1 3)))
      (set $idx 2)
      (block $xdone
        (loop $xlp
          (br_if $xdone (i32.ge_u $idx $len))
          (set $cont (i32.load8_u (i32.add $ptr $idx)))
          (set $lo (i64.or (i64.shl $lo (i64.const 6)) (i64.extend_i32_u (i32.and $cont 63))))
          (set $idx (i32.add $idx 1))
          (br $xlp)))
      (global.set $ret_tok $lo)
      (return $len))
    (if (i32.eq (i32.and $b0 224) 192)
      (then (set $len 2) (set $lo (i64.extend_i32_u (i32.and $b0 31))))
      (else
        (if (i32.eq (i32.and $b0 240) 224)
          (then (set $len 3) (set $lo (i64.extend_i32_u (i32.and $b0 15))))
          (else
            (if (i32.eq (i32.and $b0 248) 240)
              (then (set $len 4) (set $lo (i64.extend_i32_u (i32.and $b0 7))))
              (else
                (if (i32.eq (i32.and $b0 252) 248)
                  (then (set $len 5) (set $lo (i64.extend_i32_u (i32.and $b0 3))))
                  (else
                    (if (i32.eq (i32.and $b0 254) 252)
                      (then (set $len 6) (set $lo (i64.extend_i32_u (i32.and $b0 1))))
                      (else (set $len 7) (set $lo (i64.const 0))))))))))))
    (when (i32.gt_u (i32.add $ptr $len) $end) (return 0))
    (set $idx 1)
    (block $cdone
      (loop $clp
        (br_if $cdone (i32.ge_u $idx $len))
        (set $cont (i32.load8_u (i32.add $ptr $idx)))
        (set $lo (i64.or (i64.shl $lo (i64.const 6)) (i64.extend_i32_u (i32.and $cont 63))))
        (set $idx (i32.add $idx 1))
        (br $clp)))
    (global.set $ret_tok $lo)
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
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (when
          (i32.and
            (i64.ge_u $ret_tok (i64.const $SYS_REGION_START))
            (i64.le_u $ret_tok (i64.const $SYS_REGION_END)))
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
    (local $cnt      i32)
    (local $idx      i32)
    (local $start_i  i32)
    (local $end_i    i32)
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
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (set $idx (i32.add $idx 1))
        (br $hlp)))
    ;; Unescape payload tokens up to closing `Dc 261` into `$toks_b` (`i64` array).
    (set $toks_b (call $buf_new 256))
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $p $end))
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (set $tok $ret_tok)
        (br_if $pdone (i64.eq $tok (i64.const $DC_END_LITERAL)))
        (when (i64.eq $tok (i64.const $DC_ESCAPE))
          (set $step (call $decode_dctf_u64 $p $end))
          (when (i32.eqz $step) (unreachable))
          (set $p (i32.add $p $step))
          (set $tok $ret_tok))
        (call $buf_reserve $toks_b 8)
        (i64.store align=1 (i32.add (i32.load $toks_b) (i32.load offset=4 $toks_b)) $tok)
        (i32.store offset=4 $toks_b (i32.add (i32.load offset=4 $toks_b) 8))
        (br $plp)))
    (set $cnt (i32.shr_u (i32.load offset=4 $toks_b) 3))
    (set $start_i 0)
    (set $end_i $cnt)
    (when
      (i32.and
        (i32.gt_u $depth 0)
        (i32.and
          (i32.ge_u $cnt 2)
          (i32.and
            (i64.eq (i64.load align=1 (i32.load $toks_b)) (i64.const $DC_BEGIN_WASM_PROG))
            (i64.eq
              (i64.load align=1 (i32.add (i32.load $toks_b) (i32.shl (i32.sub $cnt 1) 3)))
              (i64.const $DC_END_WASM_PROG)))))
      (set $start_i 1)
      (set $end_i (i32.sub $cnt 1)))
    (set $idx $start_i)
    (block $edone
      (loop $elp
        (br_if $edone (i32.ge_u $idx $end_i))
        (set $tok (i64.load align=1 (i32.add (i32.load $toks_b) (i32.shl $idx 3))))
        (set $idx (i32.add $idx 1))
        (if (i64.eq $tok (i64.const $DC_QUOTE_ATOM))
          (then
            (call $encode_dctf_u64 $out_b $tok)
            (when (i32.lt_u $idx $end_i)
              (set $tok (i64.load align=1 (i32.add (i32.load $toks_b) (i32.shl $idx 3))))
              (set $idx (i32.add $idx 1))
              (call $encode_dctf_u64 $out_b $tok)))
          (else
            (if
              (i32.and
                (i64.ge_u $tok (i64.const $SYS_REGION_START))
                (i64.le_u $tok (i64.const $SYS_REGION_END)))
              (then (call $expand_wasm_node_into $out_b $tok (i32.add $depth 1)))
              (else (call $encode_dctf_u64 $out_b $tok)))))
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

  ;; Encodes unsigned integer `$val` as `[number: $val]` (`Dc 6 f199 <Base64 Dcs> Dc 7`).
  (func $encode_dc_num_u32 (param $out_b i32) (param $val i32)
    (local $sh i32)
    (call $encode_dctf_u64 $out_b (i64.const $DC_BEGIN_NUMBER))
    (call $encode_dctf_u64 $out_b (i64.const $FMT_INTEGER))
    (if (i32.eqz $val)
      (then (call $encode_dctf_u64 $out_b (i64.const $DC_BASE64_START)))
      (else
        (set $sh (i32.mul (i32.div_u (i32.sub 31 (i32.clz $val)) 6) 6))
        (block $done
          (loop $lp
            (br_if $done (i32.lt_s $sh 0))
            (call $encode_dctf_u64
              $out_b
              (i64.add
                (i64.const $DC_BASE64_START)
                (i64.extend_i32_u (i32.and (i32.shr_u $val $sh) 63))))
            (set $sh (i32.sub $sh 6))
            (br $lp)))))
    (call $encode_dctf_u64 $out_b (i64.const $DC_END_NUMBER)))

  ;; Encodes `$dlen` raw bytes at `$dptr` into Base64 Document Characters (`Dc 127..190`, pad `Dc 195`).
  (func $encode_b64_dcs (param $out_b i32) (param $dptr i32) (param $dlen i32)
    (local $i   i32)
    (local $rem i32)
    (local $b0  i32)
    (local $b1  i32)
    (local $b2  i32)
    (set $i 0)
    (block $done
      (loop $lp
        (set $rem (i32.sub $dlen $i))
        (br_if $done (i32.le_s $rem 0))
        (set $b0 (i32.load8_u (i32.add $dptr $i)))
        (if (i32.ge_s $rem 3)
          (then
            (set $b1 (i32.load8_u (i32.add $dptr (i32.add $i 1))))
            (set $b2 (i32.load8_u (i32.add $dptr (i32.add $i 2))))
            (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.shr_u $b0 2))))
            (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.or (i32.shl (i32.and $b0 3) 4) (i32.shr_u $b1 4)))))
            (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.or (i32.shl (i32.and $b1 15) 2) (i32.shr_u $b2 6)))))
            (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.and $b2 63))))
            (set $i (i32.add $i 3)))
          (else
            (if (i32.eq $rem 2)
              (then
                (set $b1 (i32.load8_u (i32.add $dptr (i32.add $i 1))))
                (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.shr_u $b0 2))))
                (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.or (i32.shl (i32.and $b0 3) 4) (i32.shr_u $b1 4)))))
                (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.shl (i32.and $b1 15) 2))))
                (call $encode_dctf_u64 $out_b (i64.const $DC_BASE64_PADDING))
                (set $i (i32.add $i 2)))
              (else
                (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.shr_u $b0 2))))
                (call $encode_dctf_u64 $out_b (i64.add (i64.const $DC_BASE64_START) (i64.extend_i32_u (i32.shl (i32.and $b0 3) 4))))
                (call $encode_dctf_u64 $out_b (i64.const $DC_BASE64_PADDING))
                (call $encode_dctf_u64 $out_b (i64.const $DC_BASE64_PADDING))
                (set $i (i32.add $i 1))))))
        (br $lp))))

  ;; Copies `[$src .. $src + $len)` into a fresh pure-DcTF `$buf`, tracking `Dc 255`
  ;; escapes and converting any `DcMixed3` (`0x80, 0x82, 0x83`) or legacy `DcMixed2`
  ;; (`0, 2, 3`) direct binary frames after unescaped `Dc 203` into `Dc 203 .. Dc 204`
  ;; Base64 Dcs. Handling legacy `DcMixed2` frames here keeps host runtimes free of
  ;; pin-aware mailbox translation branches.
  (func $normalize_dcmixed_to_dctf (param $src i32) (param $len i32) (result i32)
    (local $out     i32)
    (local $p       i32)
    (local $end     i32)
    (local $step    i32)
    (local $tb      i32)
    (local $tb_norm i32)
    (local $dlen    i32)
    (local $mlen    i32)
    (local $escaped i32)
    (set $out (call $buf_new (i32.add $len 64)))
    (set $p $src)
    (set $end (i32.add $src $len))
    (set $escaped 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $p $end))
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (if $escaped
          (then
            (set $escaped 0)
            (call $buf_push_bytes $out $p $step)
            (set $p (i32.add $p $step)))
          (else
            (if (i64.eq $ret_tok (i64.const $DC_ESCAPE))
              (then
                (set $escaped 1)
                (call $buf_push_bytes $out $p $step)
                (set $p (i32.add $p $step)))
              (else
                (if
                  (i32.and
                    (i64.eq $ret_tok (i64.const $DC_START_ENCAP_BINARY))
                    (i32.lt_u (i32.add $p $step) $end))
                  (then
                    (set $tb (i32.load8_u (i32.add $p $step)))
                    (set $tb_norm (i32.and $tb 127))
                    (if
                      (i32.and
                        (i32.or (i32.lt_u $tb 5) (i32.eq (i32.and $tb 192) 128))
                        (i32.or (i32.eqz $tb_norm) (i32.or (i32.eq $tb_norm 2) (i32.eq $tb_norm 3))))
                      (then
                        (call $buf_push_bytes $out $p $step)
                        (set $p (i32.add (i32.add $p $step) 1))
                        (when (i32.gt_u (i32.add $p 16) $end) (unreachable))
                        (set $dlen (call $read_be_u128_u32 $p))
                        (call $encode_dc_num_u32 $out $dlen)
                        (set $p (i32.add $p 16))
                        (when (i32.eq $tb_norm 2)
                          (when (i32.gt_u (i32.add $p 16) $end) (unreachable))
                          (set $mlen (call $read_be_u128_u32 $p))
                          (set $p (i32.add $p 16))
                          (when (i32.gt_u (i32.add $p $mlen) $end) (unreachable))
                          (call $buf_push_bytes $out $p $mlen)
                          (set $p (i32.add $p $mlen)))
                        (when (i32.eq $tb_norm 3)
                          (when (i32.gt_u (i32.add $p 32) $end) (unreachable))
                          (set $p (i32.add $p 32)))
                        (when (i32.gt_u (i32.add $p $dlen) $end) (unreachable))
                        (call $encode_b64_dcs $out $p $dlen)
                        (set $p (i32.add $p $dlen))
                        (call $encode_dctf_u64 $out (i64.const $DC_END_ENCAP_BINARY)))
                      (else
                        (call $buf_push_bytes $out $p $step)
                        (set $p (i32.add $p $step)))))
                  (else
                    (call $buf_push_bytes $out $p $step)
                    (set $p (i32.add $p $step))))))))
        (br $lp)))
    (get $out))

  ;; Copies `[$src .. $src + $len)` into a fresh `$buf`, tracking `Dc 255`
  ;; escapes and translating any legacy `DcMixed2` (`0, 2, 3`) frame type tags
  ;; after unescaped `Dc 203` to `DcMixed3` continuation-byte frame tags
  ;; (`0x80, 0x82, 0x83`) while copying length-delimited metadata, SHA-256, and
  ;; payload bytes verbatim (leaving already-`DcMixed3` frames unchanged).
  (func $normalize_dcmixed2_to_dcmixed3 (param $src i32) (param $len i32) (result i32)
    (local $out     i32)
    (local $p       i32)
    (local $end     i32)
    (local $step    i32)
    (local $tb      i32)
    (local $tb_norm i32)
    (local $dlen    i32)
    (local $mlen    i32)
    (local $escaped i32)
    (set $out (call $buf_new (i32.add $len 16)))
    (set $p $src)
    (set $end (i32.add $src $len))
    (set $escaped 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $p $end))
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (if $escaped
          (then
            (set $escaped 0)
            (call $buf_push_bytes $out $p $step)
            (set $p (i32.add $p $step)))
          (else
            (if (i64.eq $ret_tok (i64.const $DC_ESCAPE))
              (then
                (set $escaped 1)
                (call $buf_push_bytes $out $p $step)
                (set $p (i32.add $p $step)))
              (else
                (if
                  (i32.and
                    (i64.eq $ret_tok (i64.const $DC_START_ENCAP_BINARY))
                    (i32.lt_u (i32.add $p $step) $end))
                  (then
                    (set $tb (i32.load8_u (i32.add $p $step)))
                    (set $tb_norm (i32.and $tb 127))
                    (if
                      (i32.and
                        (i32.or (i32.lt_u $tb 5) (i32.eq (i32.and $tb 192) 128))
                        (i32.or (i32.eqz $tb_norm) (i32.or (i32.eq $tb_norm 2) (i32.eq $tb_norm 3))))
                      (then
                        (call $buf_push_bytes $out $p $step)
                        (set $p (i32.add (i32.add $p $step) 1))
                        (call $buf_push_u8 $out (i32.or $tb_norm 128))
                        (when (i32.gt_u (i32.add $p 16) $end) (unreachable))
                        (set $dlen (call $read_be_u128_u32 $p))
                        (call $buf_push_bytes $out $p 16)
                        (set $p (i32.add $p 16))
                        (when (i32.eq $tb_norm 2)
                          (when (i32.gt_u (i32.add $p 16) $end) (unreachable))
                          (set $mlen (call $read_be_u128_u32 $p))
                          (call $buf_push_bytes $out $p 16)
                          (set $p (i32.add $p 16))
                          (when (i32.gt_u (i32.add $p $mlen) $end) (unreachable))
                          (call $buf_push_bytes $out $p $mlen)
                          (set $p (i32.add $p $mlen)))
                        (when (i32.eq $tb_norm 3)
                          (when (i32.gt_u (i32.add $p 32) $end) (unreachable))
                          (call $buf_push_bytes $out $p 32)
                          (set $p (i32.add $p 32)))
                        (when (i32.gt_u (i32.add $p $dlen) $end) (unreachable))
                        (call $buf_push_bytes $out $p $dlen)
                        (set $p (i32.add $p $dlen)))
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
  ;; returned by `Dc 1940` (or returns `$resp_b` unchanged on a `Dc 552` error record).
  (func $unwrap_dc_1940_resp (param $resp_b i32) (result i32)
    (local $p    i32)
    (local $end  i32)
    (local $step i32)
    (local $idx  i32)
    (local $out  i32)
    (set $p (i32.load $resp_b))
    (set $end (i32.add $p (i32.load offset=4 $resp_b)))
    (when (i32.eqz (call $decode_dctf_u64 $p $end)) (return $resp_b))
    (when (i64.eq $ret_tok (i64.const $DC_BEGIN_ERROR_RECORD)) (return $resp_b))
    (when (i64.ne $ret_tok (i64.const $DC_BEGIN_LITERAL)) (return $resp_b))
    (set $idx 0)
    (block $hdone
      (loop $hlp
        (br_if $hdone (i32.eq $idx 4))
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (set $idx (i32.add $idx 1))
        (br $hlp)))
    (set $out (call $buf_new (i32.add (i32.sub $end $p) 16)))
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $p $end))
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (set $p (i32.add $p $step))
        (br_if $pdone (i64.eq $ret_tok (i64.const $DC_END_LITERAL)))
        (if (i64.eq $ret_tok (i64.const $DC_ESCAPE))
          (then
            (set $step (call $decode_dctf_u64 $p $end))
            (when (i32.eqz $step) (unreachable))
            (call $buf_push_bytes $out $p $step)
            (set $p (i32.add $p $step)))
          (else
            (call $buf_push_bytes $out (i32.sub $p $step) $step)))
        (br $plp)))
    (get $out))

  ;; Executes pure `[wasm_program]` `$prog_b` on DcTF slice `[$in_ptr .. $in_ptr + $in_len)` via `Dc 1940`.
  (func $exec_pure_wasm (param $prog_b i32) (param $in_ptr i32) (param $in_len i32) (result i32)
    (local $req_b i32)
    (local $p     i32)
    (local $end   i32)
    (local $step  i32)
    (local $tok   i64)
    (set $req_b (call $buf_new (i32.add (i32.load offset=4 $prog_b) (i32.add (i32.shl $in_len 1) 64))))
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
        (set $step (call $decode_dctf_u64 $p $end))
        (when (i32.eqz $step) (unreachable))
        (if
          (i32.or
            (i64.eq $ret_tok (i64.const $DC_ESCAPE))
            (i32.or
              (i64.eq $ret_tok (i64.const $DC_END_LITERAL))
              (i64.eq $ret_tok (i64.const $DC_QUOTE_ATOM))))
          (then (call $encode_dctf_u64 $req_b (i64.const $DC_ESCAPE))))
        (call $buf_push_bytes $req_b $p $step)
        (set $p (i32.add $p $step))
        (br $lp)))
    (call $encode_dctf_u64 $req_b (i64.const $DC_END_LITERAL))
    (call $unwrap_dc_1940_resp (call $call_cap $req_b)))

  ;; Returns `1` iff `$resp_b` begins with `Dc 552` (`Begin error record`).
  (func $is_err_buf (param $resp_b i32) (result i32)
    (local $p   i32)
    (local $end i32)
    (set $p (i32.load $resp_b))
    (set $end (i32.add $p (i32.load offset=4 $resp_b)))
    (when (i32.eqz (call $decode_dctf_u64 $p $end)) (return 0))
    (i64.eq $ret_tok (i64.const $DC_BEGIN_ERROR_RECORD)))

  (func $write_out_buf (param $b i32) (result i32)
    (i32.store $MB_OUT_PTR (i32.load $b))
    (i32.store $MB_OUT_LEN (i32.load offset=4 $b))
    (i32.const 0))

  (func (export "step") (result i32)
    (local $orig_ptr    i32)
    (local $orig_len    i32)
    (local $in_ptr      i32)
    (local $in_end      i32)
    (local $idx         i32)
    (local $byte        i32)
    (local $out_ptr     i32)
    (local $is_latin1   i32)
    (local $has_nul     i32)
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
    (set $in_ptr $orig_ptr)
    (set $in_end (i32.add $orig_ptr $orig_len))
    (set $out_ptr $in_end)
    (global.set $__heap_ptr (i32.and (i32.add $in_end 263) -8))

    ;; 1. Empty input fast path: synthesize canonical 76-byte V3 resource limits.
    (if (i32.eqz $orig_len)
      (then
        (i32.store $MB_OUT_PTR $out_ptr)
        (i32.store $CFG_VERSION 3)
        (i64.store align=1 $CFG_COMPUTE_QUOTA_BUDGET 10000000)
        (i64.store align=1 $CFG_CALL_DEPTH           256)
        (i64.store align=1 $CFG_MAX_NODES            -1)
        (i64.store align=1 $CFG_MEMORY_PAGES         65536)
        (i64.store align=1 $CFG_WALL_TIME_MS         -1)
        (i64.store align=1 $CFG_IPC_QUOTA            4194304)
        (i64.store align=1 $CFG_MAX_OUTPUT           16777216)
        (i64.store align=1 $CFG_MAX_GRAPH_BYTES      1048576)
        (i64.store align=1 $CFG_ARENA_CAP            16777216)
        (set $is_latin1 1)
        (set $has_nul 1)
        (set $idx 76))
      (else
        ;; Probe whether input is a Latin-1 binary config record (`codepoint <= 255` with NULs).
        (set $is_latin1 1)
        (set $has_nul 0)
        (set $idx 0)
        (block $probe_done
          (loop $probe_loop
            (br_if $probe_done (i32.eq $in_ptr $in_end))
            (set $byte (i32.load8_u $in_ptr))
            (if (i32.lt_u $byte 128)
              (then (set $in_ptr (i32.add $in_ptr 1)))
              (else
                (if
                  (i32.and
                    (i32.le_u (i32.add $in_ptr 2) $in_end)
                    (i32.eq (i32.and $byte 254) 194))
                  (then
                    (set $byte
                      (i32.or
                        (i32.shl (i32.and $byte 3) 6)
                        (i32.and (i32.load8_u offset=1 $in_ptr) 63)))
                    (set $in_ptr (i32.add $in_ptr 2)))
                  (else
                    (set $is_latin1 0)
                    (br $probe_done)))))
            (when (i32.eqz $byte) (set $has_nul 1))
            (when (i32.lt_u $idx $CFG_LEN)
              (i32.store8 offset=$CFG_BASE $idx $byte))
            (set $idx (i32.add $idx 1))
            (br $probe_loop)))))

    (when (i32.and $is_latin1 $has_nul)
      (when (i32.ne $idx $CFG_LEN) (unreachable))
      (when
        (i32.and
          (i32.ne (i32.load $CFG_VERSION) 3)
          (i32.ne (i32.load $CFG_VERSION) 2))
        (unreachable))
      (when (i64.eqz (i64.load align=1 $CFG_COMPUTE_QUOTA_BUDGET)) (unreachable))
      (when (i64.eqz (i64.load align=1 $CFG_CALL_DEPTH)) (unreachable))
      (i32.store $MB_OUT_PTR $out_ptr)
      (set $idx 0)
      (block $encode_done
        (loop $encode_loop
          (br_if $encode_done (i32.eq $idx $CFG_LEN))
          (if (i32.lt_u (tee $byte (i32.load8_u offset=$CFG_BASE $idx)) 128)
            (then
              (i32.store8 $out_ptr $byte)
              (set $out_ptr (i32.add $out_ptr 1)))
            (else
              (i32.store8 $out_ptr (i32.or (i32.shr_u $byte 6) 192))
              (i32.store8 offset=1 $out_ptr (i32.or (i32.and $byte 63) 128))
              (set $out_ptr (i32.add $out_ptr 2))))
          (set $idx (i32.add $idx 1))
          (br $encode_loop)))
      (i32.store $MB_OUT_LEN (i32.sub $out_ptr $in_end))
      (return 0))

    ;; 2. Full-source cold-boot path: normalize input to pure DcTF before capability yields mutate mailbox.
    (set $in_copy (call $normalize_dcmixed_to_dctf $orig_ptr $orig_len))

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

    ;; Bundle, lower, compile, and run `std/runtime/kernel_entry::kernelEntryDcs` (`Dc 264 l8590058664`).
    (set $arg_b (call $buf_new 24))
    (call $encode_dctf_u64 $arg_b (i64.const $DC_TYPE_STRING))
    (call $encode_dctf_u64 $arg_b (i64.const $KERNEL_ENTRY_DCS_ID))
    (set $kern_sr3 (call $exec_pure_wasm $f1684_wasm (i32.load $arg_b) (i32.load offset=4 $arg_b)))
    (when (call $is_err_buf $kern_sr3) (return (call $write_out_buf $kern_sr3)))
    (set $kern_sl3 (call $exec_pure_wasm $f1681_wasm (i32.load $kern_sr3) (i32.load offset=4 $kern_sr3)))
    (when (call $is_err_buf $kern_sl3) (return (call $write_out_buf $kern_sl3)))
    (set $kern_sl3 (call $exec_pure_wasm $f1683_wasm (i32.load $kern_sl3) (i32.load offset=4 $kern_sl3)))
    (when (call $is_err_buf $kern_sl3) (return (call $write_out_buf $kern_sl3)))
    (set $kern_wasm (call $exec_pure_wasm $f1680_wasm (i32.load $kern_sl3) (i32.load offset=4 $kern_sl3)))
    (when (call $is_err_buf $kern_wasm) (return (call $write_out_buf $kern_wasm)))

    (set $res_b (call $exec_pure_wasm $kern_wasm (i32.load $in_copy) (i32.load offset=4 $in_copy)))
    (set $res_b (call $normalize_dcmixed2_to_dcmixed3 (i32.load $res_b) (i32.load offset=4 $res_b)))
    (call $write_out_buf $res_b)
  )
)
