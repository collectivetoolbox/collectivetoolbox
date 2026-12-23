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

;; Stage 0 bootstrap module bundler (`f1683` `BundleStage1ForWasm`).
;;
;; Resolves transitive pure Stage 1 StageL 3 (`Dc 2192` .. `Dc 2193`) module
;; dependencies and prepends the Stage 0 `.WASM` operator KV map
;; (`Dc 559` .. `Dc 560`) exclusively over raw System-block capability
;; `Dc 1961` (`Direct raw query of System block of global graph`), without
;; invoking `Dc 1939` (`Minimal query of system graph`) or any pre-lowered code.
;;
;; Adapted from `stage_0_impls/f1680_stagel3_to_wasm.wat` (bump arena and DcTF
;; framing), `impls/std/formats/dcdata/{raw_graph_client,active_folding,graph_client}.sr3`
;; (raw capability caching, `Dc 591`/`592`/`610`/`570` active-node folding, and
;; interned node expansion), and `impls/std/formats/dcstring/bundler.sr3`
;; (Stage 1 namespace/helper bundling and Stage 0 `.WASM` operator KV map).
(module
  (memory (export "memory") 1)

  ;; Linear-memory mailbox header offsets (bytes 0..16)
  (const $MB_IN_PTR  0)
  (const $MB_IN_LEN  4)
  (const $MB_OUT_PTR 8)
  (const $MB_OUT_LEN 12)

  ;; Core Document Character codepoints (`1_114_112 + short_id`)
  (const $SHORT_BASE                    1114112)
  (const $SHORT_MAX                     2228223)
  (const $FMT_BASE                      2228224)
  (const $FMT_MAX                       3342335)

  (const $DC_BEGIN_NUMBER               1114118) ;; Dc 6
  (const $DC_END_NUMBER                 1114119) ;; Dc 7
  (const $DC_BASE64_START               1114239) ;; Dc 127
  (const $DC_BASE64_16                  1114255) ;; Dc 143 (digit 16 -> 1024 = 16*64 + 0)
  (const $DC_START_ENCAP_BINARY         1114315) ;; Dc 203
  (const $DC_END_ENCAP_BINARY           1114316) ;; Dc 204
  (const $DC_BEGIN_SL_COMMENT           1114358) ;; Dc 246
  (const $DC_BEGIN_SL_COMMENT_NL        1114359) ;; Dc 247
  (const $DC_END_SL_COMMENT             1114360) ;; Dc 248
  (const $DC_BEGIN_BLK_COMMENT          1114361) ;; Dc 249
  (const $DC_BEGIN_BLK_COMMENT_NL       1114362) ;; Dc 250
  (const $DC_END_BLK_COMMENT            1114363) ;; Dc 251
  (const $DC_ESCAPE                     1114367) ;; Dc 255
  (const $DC_BEGIN_LITERAL              1114372) ;; Dc 260
  (const $DC_END_LITERAL                1114373) ;; Dc 261
  (const $DC_BEGIN_TYPE_DEF             1114374) ;; Dc 262
  (const $DC_END_TYPE_DEF               1114375) ;; Dc 263
  (const $DC_TYPE_STRING                1114376) ;; Dc 264
  (const $DC_BEGIN_IDENTIFIER           1114382) ;; Dc 270
  (const $DC_END_IDENTIFIER             1114383) ;; Dc 271
  (const $DC_PARAM_SLURPY               1114386) ;; Dc 274
  (const $DC_TYPE_ANY                   1114387) ;; Dc 275
  (const $DC_TYPE_ROUTINE               1114392) ;; Dc 280
  (const $DC_BEGIN_LIST                 1114422) ;; Dc 310
  (const $DC_END_LIST                   1114423) ;; Dc 311
  (const $DC_LIST_SEP                   1114424) ;; Dc 312
  (const $DC_OPTIONAL_ABSENT            1114428) ;; Dc 316
  (const $DC_BEGIN_FORMAT_REPR          1114623) ;; Dc 511
  (const $DC_END_FORMAT_REPR            1114624) ;; Dc 512
  (const $DC_FILE_PATH_DELIM            1114625) ;; Dc 513
  (const $DC_BEGIN_KV_PAIR              1114626) ;; Dc 514
  (const $DC_END_KV_PAIR                1114627) ;; Dc 515
  (const $DC_TYPE_INTERSECTION          1114628) ;; Dc 516
  (const $DC_BOOLEAN_TRUE               1114629) ;; Dc 517
  (const $DC_BOOLEAN_FALSE              1114630) ;; Dc 518
  (const $DC_BEGIN_ERROR_RECORD         1114664) ;; Dc 552
  (const $DC_END_ERROR_RECORD           1114665) ;; Dc 553
  (const $DC_BEGIN_KV_MAP               1114671) ;; Dc 559
  (const $DC_END_KV_MAP                 1114672) ;; Dc 560
  (const $DC_PREFERRED                  1114682) ;; Dc 570
  (const $DC_DECOMPOSITION              1114683) ;; Dc 571
  (const $DC_PROGRAMMATIC_IDENT         1114686) ;; Dc 574
  (const $DC_HAS_A                      1114696) ;; Dc 584
  (const $DC_IS_INSTANCE_OF             1114698) ;; Dc 586
  (const $DC_SUPERSEDES                 1114703) ;; Dc 591
  (const $DC_RETRACTS                   1114704) ;; Dc 592
  (const $DC_CROSS_REFERENCE            1114705) ;; Dc 593
  (const $DC_IS_ASSOCIATED_WITH         1114710) ;; Dc 598
  (const $DC_SELF_REFERENCE             1114711) ;; Dc 599
  (const $DC_WILDCARD_PATTERN           1114712) ;; Dc 600
  (const $DC_HAS_VALUE                  1114722) ;; Dc 610
  (const $DC_CANONICAL_DECOMP           1114723) ;; Dc 611
  (const $DC_SEMANTIC_DECOMP            1114726) ;; Dc 614
  (const $DC_ENCLOSING_DOCUMENT         1114727) ;; Dc 615
  (const $DC_EVALUATE_VALUE_AS_ATOM     1114728) ;; Dc 616
  (const $DC_BEGIN_GRAPH_NODE_DEF       1114729) ;; Dc 617
  (const $DC_END_GRAPH_NODE_DEF         1114730) ;; Dc 618
  (const $DC_SUPPORT_WIP                1114739) ;; Dc 627
  (const $DC_DISTRIBUTE_OVER_EACH       1114750) ;; Dc 638
  (const $DC_TYPE_ATOM_DC               1114752) ;; Dc 640
  (const $DC_SYSTEM_MOST_RECENT_NODE_ID 1114753) ;; Dc 641
  (const $DC_IS_STABLE                  1114757) ;; Dc 645
  (const $DC_IN_CONTEXT_OF              1114758) ;; Dc 646
  (const $DC_WASM_START                 1114759) ;; Dc 647
  (const $DC_BEGIN_WASM_PROGRAM         1116039) ;; Dc 1927
  (const $DC_END_WASM_PROGRAM           1116040) ;; Dc 1928
  (const $DC_RESOLVE_TO_PIN             1116050) ;; Dc 1938
  (const $DC_CAPABILITY_DENY            1116067) ;; Dc 1955
  (const $DC_RAW_SYSTEM_GRAPH_QUERY     1116073) ;; Dc 1961
  (const $DC_EM3_MODULE_NAME            1116074) ;; Dc 1962
  (const $DC_EM3_MODULE_PATH            1116075) ;; Dc 1963
  (const $DC_BEGIN_PIN_DESCRIPTION      1116077) ;; Dc 1965
  (const $DC_END_PIN_DESCRIPTION        1116078) ;; Dc 1966
  (const $DC_MOST_RECENT_GLOBAL_NODE_ID 1116079) ;; Dc 1967
  (const $DC_STAGE_L_INTERNAL_ITEM      1116118) ;; Dc 2006

  ;; StageL / StageR structural & operator Document Character codepoints
  (const $DC_BEGIN_MODULE               1116304) ;; Dc 2192
  (const $DC_END_MODULE                 1116305) ;; Dc 2193
  (const $DC_NAMESPACE_DECL             1116306) ;; Dc 2194
  (const $DC_BEGIN_USE_IMPORT           1116307) ;; Dc 2195
  (const $DC_END_USE_IMPORT             1116308) ;; Dc 2196
  (const $DC_USE_IMPORT_ITEM            1116309) ;; Dc 2197
  (const $DC_DECLARE_CONST              1116311) ;; Dc 2199
  (const $DC_DECLARE_PUB                1116312) ;; Dc 2200
  (const $DC_TYPED_VALUE_REF            1116314) ;; Dc 2202
  (const $DC_BEGIN_ROUTINE_DECL         1116315) ;; Dc 2203
  (const $DC_END_ROUTINE_DECL           1116316) ;; Dc 2204
  (const $DC_ROUTINE_PARAM              1116317) ;; Dc 2205
  (const $DC_BEGIN_TEST_BLOCK           1116318) ;; Dc 2206
  (const $DC_END_TEST_BLOCK             1116319) ;; Dc 2207
  (const $DC_BEGIN_ROUTINE_CALL         1116323) ;; Dc 2211
  (const $DC_END_ROUTINE_CALL           1116324) ;; Dc 2212
  (const $DC_BEGIN_POS_STRUCT_DECL      1116329) ;; Dc 2217
  (const $DC_END_POS_STRUCT_DECL        1116330) ;; Dc 2218
  (const $DC_BEGIN_POS_STRUCT_VAL       1116331) ;; Dc 2219
  (const $DC_BEGIN_STAGER_MODULE        1116333) ;; Dc 2221
  (const $DC_END_STAGER_MODULE          1116334) ;; Dc 2222
  (const $DC_DECLARE_BRAND_TYPE         1116335) ;; Dc 2223
  (const $DC_BEGIN_NAMED_STRUCT_DECL    1116336) ;; Dc 2224
  (const $DC_END_NAMED_STRUCT_DECL      1116337) ;; Dc 2225
  (const $DC_BEGIN_NAMED_STRUCT_VAL     1116339) ;; Dc 2227
  (const $DC_BEGIN_ENUM_DECL            1116342) ;; Dc 2230
  (const $DC_END_ENUM_DECL              1116343) ;; Dc 2231
  (const $DC_ENUM_VARIANT_VAL           1116345) ;; Dc 2233
  (const $DC_ERROR_TAG_VAL              1116350) ;; Dc 2238
  (const $DC_QUOTE_ATOM                 1116351) ;; Dc 2239
  (const $DC_BEGIN_ROUTINE              1116352) ;; Dc 2240
  (const $DC_END_ROUTINE                1116353) ;; Dc 2241
  (const $DC_ENCLOSING_ROUTINE          1116354) ;; Dc 2242
  (const $DC_BEGIN_MATCH                1116568) ;; Dc 2456
  (const $DC_PROPAGATE_OP               1116571) ;; Dc 2459
  (const $DC_ADD_OP                     1116624) ;; Dc 2512
  (const $DC_EQ_OP                      1116647) ;; Dc 2535
  (const $DC_NE_OP                      1116648) ;; Dc 2536
  (const $DC_SEQ_CONCAT_OP              1116658) ;; Dc 2546
  (const $DC_GET_NAMED_FIELD_OP         1116661) ;; Dc 2549
  (const $DC_BYTE_LEN_OP                1116684) ;; Dc 2572
  (const $DC_STAGEL_LIST_TYPE           1116688) ;; Dc 2576
  (const $DC_STAGEL_BUF_TYPE            1116689) ;; Dc 2577
  (const $DC_STAGEL_BUF_NEW             1116692) ;; Dc 2580
  (const $DC_STAGEL_BUF_FREEZE          1116697) ;; Dc 2585
  (const $DC_MAKE_RAT_OP                1116721) ;; Dc 2609
  (const $DC_SEQ_IMPLODE_OP             1116727) ;; Dc 2615
  (const $DC_REQUEST_HOST_CAPABILITY_OP 1116728) ;; Dc 2616
  (const $DC_TYPE_TUPLE                 1116784) ;; Dc 2672
  (const $DC_TYPE_STRUCT                1116785) ;; Dc 2673
  (const $DC_TYPE_OPTION                1116786) ;; Dc 2674
  (const $DC_TYPE_RESULT                1116787) ;; Dc 2675
  (const $DC_TYPE_NOMINAL               1116791) ;; Dc 2679
  (const $DC_IS_DETERMINISTIC           1116848) ;; Dc 2736
  (const $DC_IS_MEMBER_OF               1116849) ;; Dc 2737

  ;; Format Document Character codepoints (`2_228_224 + format_id`)
  (const $FMT_INTEGER                   2228423) ;; f199
  (const $FMT_U8                        2228427) ;; f203
  (const $FMT_U128                      2228435) ;; f211
  (const $FMT_I128                      2228436) ;; f212
  (const $FMT_FILENAME                  2228452) ;; f228
  (const $FMT_FILEPATH                  2228453) ;; f229
  (const $FMT_RATIONAL                  2228569) ;; f345
  (const $FMT_DC_MIXED                  2228708) ;; f484

  ;; Exported bump heap pointer preserved across `__ctb_capability_yield`
  (global $__heap_ptr        (export "__heap_ptr") (mut i32) (i32.const 256))

  ;; Scratch return registers for multi-value internal helpers
  (global $ret_i32_a         (mut i32) (i32.const 0))
  (global $ret_i32_b         (mut i32) (i32.const 0))
  (global $ret_i32_c         (mut i32) (i32.const 0))
  (global $ret_i64_lo        (mut i64) (i64.const 0))
  (global $ret_i64_hi        (mut i64) (i64.const 0))

  ;; Pin state, error buffer, and 1024-bucket raw graph / active-folding caches
  (global $has_pin             (mut i32) (i32.const 0))
  (global $pin_id              (mut i64) (i64.const 0))
  (global $err_toks            (mut i32) (i32.const 0))
  (global $raw_cache_buckets   (mut i32) (i32.const 0)) ;; 1024 * i32 ($buf of RawCacheEntry* or 0)
  (global $act_memo_buckets    (mut i32) (i32.const 0)) ;; 1024 * i32 ($buf of ActMemoEntry* or 0)
  (global $node_verb_buckets   (mut i32) (i32.const 0)) ;; 1024 * i32 ($buf of NodeVerbEntry* or 0)
  (global $rev_tables_loaded   (mut i32) (i32.const 0)) ;; 1 once [Dc 591] / [Dc 592] tables indexed
  (global $sup_target_buckets  (mut i32) (i32.const 0)) ;; 1024 * i32 ($buf of TargetSidPair* or 0)
  (global $ret_target_buckets  (mut i32) (i32.const 0)) ;; 1024 * i32 ($buf of TargetSidPair* or 0)
  (global $sl_int_loaded       (mut i32) (i32.const 0)) ;; 1 once [Dc 2737, *, Dc 2006] set loaded
  (global $sl_int_set          (mut i32) (i32.const 0)) ;; $u128_set of StageLInternalItem entity IDs

  ;; Option B host capability yield hook (rewritten at runtime by `wasm_quota`)
  (func $__ctb_capability_yield (export "__ctb_capability_yield")
    (nop))

  ;; ---------------------------------------------------------------------------
  ;; 1. Zero-initialized bump arena & dynamic buffers
  ;; ---------------------------------------------------------------------------

  (func $alloc (param $bytes i32) (result i32)
    (local $aligned i32)
    (local $res     i32)
    (local $need    i32)
    (local $cap     i32)
    (local $pages   i32)
    (when (i32.le_s $bytes 0) (set $bytes 8))
    (set $aligned (i32.and (i32.add $bytes 7) -8))
    (set $res $__heap_ptr)
    (when (i32.lt_u $res 256) (set $res 256))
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

  (func $slice_eq (param $p1 i32) (param $l1 i32) (param $p2 i32) (param $l2 i32) (result i32)
    (local $i i32)
    (when (i32.ne $l1 $l2) (return 0))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $l1))
        (when
          (i32.ne
            (i32.load8_u (i32.add $p1 $i))
            (i32.load8_u (i32.add $p2 $i)))
          (return 0))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 1))

  ;; Dynamic byte/array buffer (`+0 ptr, +4 len_bytes, +8 cap_bytes`)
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

  (func $buf_eq (param $b1 i32) (param $b2 i32) (result i32)
    (call $slice_eq
      (i32.load $b1) (i32.load offset=4 $b1)
      (i32.load $b2) (i32.load offset=4 $b2)))

  (func $buf_push_i32 (param $b i32) (param $v i32)
    (local $len i32)
    (call $buf_reserve $b 4)
    (set $len (i32.load offset=4 $b))
    (i32.store align=1 (i32.add (i32.load $b) $len) $v)
    (i32.store offset=4 $b (i32.add $len 4)))

  (func $buf_count_i32 (param $b i32) (result i32)
    (i32.shr_u (i32.load offset=4 $b) 2))

  (func $buf_get_i32 (param $b i32) (param $idx i32) (result i32)
    (when (i32.ge_u $idx (i32.shr_u (i32.load offset=4 $b) 2)) (unreachable))
    (i32.load align=1 (i32.add (i32.load $b) (i32.shl $idx 2))))

  (func $buf_set_i32 (param $b i32) (param $idx i32) (param $v i32)
    (when (i32.ge_u $idx (i32.shr_u (i32.load offset=4 $b) 2)) (unreachable))
    (i32.store align=1 (i32.add (i32.load $b) (i32.shl $idx 2)) $v))

  (func $buf_contains_buf (param $list_b i32) (param $cand_b i32) (result i32)
    (local $n i32)
    (local $i i32)
    (set $n (call $buf_count_i32 $list_b))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (when (call $buf_eq (call $buf_get_i32 $list_b $i) $cand_b)
          (return 1))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 0))

  (func $buf_push_unique_buf (param $list_b i32) (param $cand_b i32)
    (when (i32.eqz (call $buf_contains_buf $list_b $cand_b))
      (call $buf_push_i32 $list_b $cand_b)))

  ;; 128-bit Token buffer (`16` bytes per token: `+0 lo: i64, +8 hi: i64`)
  (func $tok_buf_new (param $cap_toks i32) (result i32)
    (when (i32.lt_s $cap_toks 4) (set $cap_toks 4))
    (call $buf_new (i32.shl $cap_toks 4)))

  (func $tok_count (param $tb i32) (result i32)
    (i32.shr_u (i32.load offset=4 $tb) 4))

  (func $tok_lo (param $tb i32) (param $idx i32) (result i64)
    (when (i32.ge_u $idx (i32.shr_u (i32.load offset=4 $tb) 4)) (return (i64.const 0)))
    (i64.load align=1 (i32.add (i32.load $tb) (i32.shl $idx 4))))

  (func $tok_hi (param $tb i32) (param $idx i32) (result i64)
    (when (i32.ge_u $idx (i32.shr_u (i32.load offset=4 $tb) 4)) (return (i64.const 0)))
    (i64.load align=1 (i32.add (i32.add (i32.load $tb) (i32.shl $idx 4)) 8)))

  ;; Returns 32-bit codepoint (`0 .. 0x3FF_FFFF`) when `hi == 0 && lo <= 0x3FF_FFFF`, else `-1`.
  (func $tok_cp (param $tb i32) (param $idx i32) (result i32)
    (local $lo i64)
    (local $hi i64)
    (when (i32.ge_u $idx (i32.shr_u (i32.load offset=4 $tb) 4)) (return -1))
    (set $lo (i64.load align=1 (i32.add (i32.load $tb) (i32.shl $idx 4))))
    (set $hi (i64.load align=1 (i32.add (i32.add (i32.load $tb) (i32.shl $idx 4)) 8)))
    (when (i64.ne $hi (i64.const 0)) (return -1))
    (when (i64.gt_u $lo (i64.const 67108863)) (return -1))
    (i32.wrap_i64 $lo))

  (func $u128_short_id (param $lo i64) (param $hi i64) (result i32)
    (when (i64.ne $hi (i64.const 0)) (return -1))
    (when (i64.lt_u $lo (i64.const 1114112)) (return -1))
    (when (i64.gt_u $lo (i64.const 2228223)) (return -1))
    (i32.wrap_i64 (i64.sub $lo (i64.const 1114112))))

  (func $u128_format_id (param $lo i64) (param $hi i64) (result i32)
    (when (i64.ne $hi (i64.const 0)) (return -1))
    (when (i64.lt_u $lo (i64.const 2228224)) (return -1))
    (when (i64.gt_u $lo (i64.const 3342335)) (return -1))
    (i32.wrap_i64 (i64.sub $lo (i64.const 2228224))))

  (func $u128_is_sys_id (param $lo i64) (param $hi i64) (result i32)
    (when (i64.ne $hi (i64.const 0)) (return 0))
    (i32.and
      (i64.ge_u $lo (i64.const 8589934592))
      (i64.le_u $lo (i64.const 17179869183))))

  (func $tok_short_id (param $tb i32) (param $idx i32) (result i32)
    (call $u128_short_id (call $tok_lo $tb $idx) (call $tok_hi $tb $idx)))

  (func $tok_format_id (param $tb i32) (param $idx i32) (result i32)
    (call $u128_format_id (call $tok_lo $tb $idx) (call $tok_hi $tb $idx)))

  (func $tok_is_sys_id (param $tb i32) (param $idx i32) (result i32)
    (call $u128_is_sys_id (call $tok_lo $tb $idx) (call $tok_hi $tb $idx)))

  (func $u128_eq (param $lo1 i64) (param $hi1 i64) (param $lo2 i64) (param $hi2 i64) (result i32)
    (i32.and (i64.eq $lo1 $lo2) (i64.eq $hi1 $hi2)))

  (func $u128_lt (param $lo1 i64) (param $hi1 i64) (param $lo2 i64) (param $hi2 i64) (result i32)
    (if (result i32) (i64.ne $hi1 $hi2)
      (then (i64.lt_u $hi1 $hi2))
      (else (i64.lt_u $lo1 $lo2))))

  (func $tok_push (param $tb i32) (param $lo i64) (param $hi i64)
    (local $len i32)
    (local $dst i32)
    (call $buf_reserve $tb 16)
    (set $len (i32.load offset=4 $tb))
    (set $dst (i32.add (i32.load $tb) $len))
    (i64.store align=1 $dst $lo)
    (i64.store align=1 offset=8 $dst $hi)
    (i32.store offset=4 $tb (i32.add $len 16)))

  (func $tok_push_cp (param $tb i32) (param $cp i32)
    (call $tok_push $tb (i64.extend_i32_u $cp) (i64.const 0)))

  (func $tok_push_u64 (param $tb i32) (param $id i64)
    (call $tok_push $tb $id (i64.const 0)))

  (func $tok_extend_range (param $dst i32) (param $src i32) (param $start i32) (param $end i32)
    (local $n i32)
    (set $n (call $tok_count $src))
    (when (i32.gt_u $end $n) (set $end $n))
    (when (i32.ge_u $start $end) (return))
    (call $buf_push_bytes
      $dst
      (i32.add (i32.load $src) (i32.shl $start 4))
      (i32.shl (i32.sub $end $start) 4)))

  (func $tok_extend (param $dst i32) (param $src i32)
    (call $tok_extend_range $dst $src 0 (call $tok_count $src)))

  (func $tok_slice (param $src i32) (param $start i32) (param $end i32) (result i32)
    (local $out i32)
    (when (i32.gt_u $start $end) (set $start $end))
    (set $out (call $tok_buf_new (i32.sub $end $start)))
    (call $tok_extend_range $out $src $start $end)
    (get $out))

  (func $tok_list_eq (param $a i32) (param $b i32) (result i32)
    (call $buf_eq $a $b))

  ;; 64-bucket `u128` hash set (`64` * `$tok_buf` buckets)
  (func $u128_set_new (result i32)
    (local $arr i32)
    (local $i   i32)
    (set $arr (call $alloc 256))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i 64))
        (i32.store (i32.add $arr (i32.shl $i 2)) (call $tok_buf_new 4))
        (set $i (i32.add $i 1))
        (br $lp)))
    (get $arr))

  (func $u128_bucket_idx (param $lo i64) (param $hi i64) (result i32)
    (i32.and
      (i32.wrap_i64
        (i64.xor
          (i64.xor $lo (i64.shr_u $lo (i64.const 32)))
          $hi))
      63))

  (func $u128_set_contains (param $set_ptr i32) (param $lo i64) (param $hi i64) (result i32)
    (local $b i32)
    (local $n i32)
    (local $i i32)
    (set $b (i32.load (i32.add $set_ptr (i32.shl (call $u128_bucket_idx $lo $hi) 2))))
    (set $n (call $tok_count $b))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (when (call $u128_eq (call $tok_lo $b $i) (call $tok_hi $b $i) $lo $hi)
          (return 1))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 0))

  (func $u128_set_insert (param $set_ptr i32) (param $lo i64) (param $hi i64)
    (local $b i32)
    (when (call $u128_set_contains $set_ptr $lo $hi) (return))
    (set $b (i32.load (i32.add $set_ptr (i32.shl (call $u128_bucket_idx $lo $hi) 2))))
    (call $tok_push $b $lo $hi))

  (func $tok_list_contains (param $tb i32) (param $lo i64) (param $hi i64) (result i32)
    (local $n i32)
    (local $i i32)
    (set $n (call $tok_count $tb))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (when (call $u128_eq (call $tok_lo $tb $i) (call $tok_hi $tb $i) $lo $hi)
          (return 1))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 0))

  (func $tok_push_unique (param $tb i32) (param $lo i64) (param $hi i64)
    (when (i32.eqz (call $tok_list_contains $tb $lo $hi))
      (call $tok_push $tb $lo $hi)))

  ;; ---------------------------------------------------------------------------
  ;; 2. Canonical `DcTF` (`f641`) 128-bit Codec & Error Records
  ;; ---------------------------------------------------------------------------

  (func $u128_shr (param $lo i64) (param $hi i64) (param $sh i32) (result i64)
    (when (i32.eqz $sh)
      (global.set $ret_i64_hi $hi)
      (return $lo))
    (when (i32.ge_u $sh 128)
      (global.set $ret_i64_hi (i64.const 0))
      (return (i64.const 0)))
    (when (i32.ge_u $sh 64)
      (global.set $ret_i64_hi (i64.const 0))
      (return (i64.shr_u $hi (i64.extend_i32_u (i32.sub $sh 64)))))
    (global.set $ret_i64_hi (i64.shr_u $hi (i64.extend_i32_u $sh)))
    (i64.or
      (i64.shr_u $lo (i64.extend_i32_u $sh))
      (i64.shl $hi (i64.extend_i32_u (i32.sub 64 $sh)))))

  (func $u128_clz (param $lo i64) (param $hi i64) (result i32)
    (if (result i32) (i64.ne $hi (i64.const 0))
      (then (i32.wrap_i64 (i64.clz $hi)))
      (else (i32.add 64 (i32.wrap_i64 (i64.clz $lo))))))

  ;; Appends canonical `DcTF` bytes for `(lo, hi)` into `$out_b`.
  (func $encode_dctf_one (param $out_b i32) (param $lo i64) (param $hi i64)
    (local $cont_cnt  i32)
    (local $lead_pref i32)
    (local $top_sh    i32)
    (local $idx       i32)
    (local $sh        i32)
    (local $bits      i32)
    (local $k         i32)
    (local $top2      i32)
    (local $shr_lo    i64)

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
            (i32.or
              128
              (i32.and (i32.wrap_i64 (i64.shr_u $lo (i64.extend_i32_u $sh))) 63)))
          (set $idx (i32.add $idx 1))
          (br $clp)))
      (return))

    (set $bits (i32.sub 128 (call $u128_clz $lo $hi)))
    (if (i32.le_u $bits 38)
      (then (set $k 0))
      (else (set $k (i32.div_u (i32.add (i32.sub $bits 38) 5) 6))))
    (set $cont_cnt (i32.add $k 6))
    (set $top_sh (i32.mul $cont_cnt 6))
    (if (i32.lt_u $top_sh 128)
      (then
        (set $shr_lo (call $u128_shr $lo $hi $top_sh))
        (set $top2 (i32.and (i32.wrap_i64 $shr_lo) 3)))
      (else (set $top2 0)))
    (call $buf_push_u8 $out_b 255)
    (call $buf_push_u8 $out_b (i32.or 128 (i32.or (i32.shl $k 2) $top2)))
    (set $idx 0)
    (block $xdone
      (loop $xlp
        (br_if $xdone (i32.ge_u $idx $cont_cnt))
        (set $sh (i32.mul (i32.sub (i32.sub $cont_cnt 1) $idx) 6))
        (set $shr_lo (call $u128_shr $lo $hi $sh))
        (call $buf_push_u8 $out_b (i32.or 128 (i32.and (i32.wrap_i64 $shr_lo) 63)))
        (set $idx (i32.add $idx 1))
        (br $xlp))))

  (func $encode_dctf_stream (param $tb i32) (result i32)
    (local $n   i32)
    (local $i   i32)
    (local $out i32)
    (set $n (call $tok_count $tb))
    (set $out (call $buf_new (i32.add (i32.shl $n 2) 64)))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (call $encode_dctf_one $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
        (set $i (i32.add $i 1))
        (br $lp)))
    (get $out))

  ;; Decodes one canonical `DcTF` token at `[$ptr .. $end)`.
  ;; Returns byte length (`1..=23`, or `0` if invalid), setting `$ret_i64_lo` / `$ret_i64_hi`.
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
      (global.set $ret_i64_lo (i64.extend_i32_u $b0))
      (global.set $ret_i64_hi (i64.const 0))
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
      (global.set $ret_i64_lo $lo)
      (global.set $ret_i64_hi $hi)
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
        (set $lo
          (i64.or
            (i64.shl $lo (i64.const 6))
            (i64.extend_i32_u (i32.and $cont 63))))
        (set $idx (i32.add $idx 1))
        (br $clp)))
    (when (i64.lt_u $lo $min_lo) (return 0))
    (global.set $ret_i64_lo $lo)
    (global.set $ret_i64_hi (i64.const 0))
    (get $len))

  ;; Decodes `[$ptr .. $ptr + $len)` into a `$tok_buf`, returning `0` on invalid DcTF.
  (func $decode_dctf_stream (param $ptr i32) (param $len i32) (result i32)
    (local $end  i32)
    (local $tb   i32)
    (local $used i32)
    (set $end (i32.add $ptr $len))
    (set $tb (call $tok_buf_new (i32.add (i32.shr_u $len 2) 4)))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $ptr $end))
        (set $used (call $decode_dctf_one $ptr $end))
        (when (i32.eqz $used) (return 0))
        (call $tok_push $tb $ret_i64_lo $ret_i64_hi)
        (set $ptr (i32.add $ptr $used))
        (br $lp)))
    (get $tb))

  ;; Constructs a `Dc 552 .. Dc 553` error record from up to 16 packed ASCII bytes.
  (func $set_err_short (param $len i32) (param $w0 i64) (param $w1 i64)
    (local $tmp i32)
    (local $tb  i32)
    (local $i   i32)
    (when (global.get $err_toks) (return))
    (set $tmp (call $alloc 16))
    (i64.store $tmp $w0)
    (i64.store offset=8 $tmp $w1)
    (set $tb (call $tok_buf_new (i32.add $len 2)))
    (call $tok_push_cp $tb $DC_BEGIN_ERROR_RECORD)
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $len))
        (call $tok_push_cp $tb (i32.load8_u (i32.add $tmp $i)))
        (set $i (i32.add $i 1))
        (br $lp)))
    (call $tok_push_cp $tb $DC_END_ERROR_RECORD)
    (global.set $err_toks $tb))

  (func $is_error_record (param $tb i32) (result i32)
    (when (i32.lt_u (call $tok_count $tb) 2) (return 0))
    (i32.eq (call $tok_cp $tb 0) $DC_BEGIN_ERROR_RECORD))

  ;; Formats a 64-bit unsigned integer as decimal ASCII into byte `$buf`.
  (func $buf_push_u64_dec (param $b i32) (param $v i64)
    (local $tmp i32)
    (local $n   i32)
    (when (i64.eqz $v)
      (call $buf_push_u8 $b 48)
      (return))
    (set $tmp (call $alloc 24))
    (set $n 0)
    (block $done
      (loop $lp
        (br_if $done (i64.eqz $v))
        (i32.store8
          (i32.add $tmp $n)
          (i32.add 48 (i32.wrap_i64 (i64.rem_u $v (i64.const 10)))))
        (set $v (i64.div_u $v (i64.const 10)))
        (set $n (i32.add $n 1))
        (br $lp)))
    (block $edone
      (loop $elp
        (br_if $edone (i32.eqz $n))
        (set $n (i32.sub $n 1))
        (call $buf_push_u8 $b (i32.load8_u (i32.add $tmp $n)))
        (br $elp))))

  ;; Appends canonical shorthand ASCII (`l<id>`, `f<id>`, `<short>`, `u<cp>`) to `$b`.
  (func $buf_push_dc_shorthand (param $b i32) (param $lo i64) (param $hi i64)
    (when (i32.or (i64.ne $hi (i64.const 0)) (i64.ge_u $lo (i64.const 3342336)))
      (call $buf_push_u8 $b 108) ;; 'l'
      (call $buf_push_u64_dec $b $lo)
      (return))
    (when (i64.ge_u $lo (i64.const 2228224))
      (call $buf_push_u8 $b 102) ;; 'f'
      (call $buf_push_u64_dec $b (i64.sub $lo (i64.const 2228224)))
      (return))
    (when (i64.ge_u $lo (i64.const 1114112))
      (call $buf_push_u64_dec $b (i64.sub $lo (i64.const 1114112)))
      (return))
    (call $buf_push_u8 $b 117) ;; 'u'
    (call $buf_push_u64_dec $b $lo))

  (func $is_valid_routine_ident (param $b i32) (result i32)
    (local $ptr i32)
    (local $len i32)
    (local $i   i32)
    (local $c   i32)
    (local $au  i32)
    (local $dig i32)
    (when (i32.eqz $b) (return 0))
    (set $ptr (i32.load $b))
    (set $len (i32.load offset=4 $b))
    (when (i32.eqz $len) (return 0))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $len))
        (set $c (i32.load8_u (i32.add $ptr $i)))
        (set $au
          (i32.or
            (i32.and (i32.ge_u $c 65) (i32.le_u $c 90))
            (i32.or
              (i32.and (i32.ge_u $c 97) (i32.le_u $c 122))
              (i32.eq $c 95))))
        (set $dig (i32.and (i32.ge_u $c 48) (i32.le_u $c 57)))
        (if (i32.eqz $i)
          (then (when (i32.eqz $au) (return 0)))
          (else (when (i32.eqz (i32.or $au $dig)) (return 0))))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 1))

  ;; ---------------------------------------------------------------------------
  ;; 3. Token-Dc Framing, Literal / Identifier / FilePath Helpers, & Scanners
  ;; ---------------------------------------------------------------------------

  (func $tok_push_atom (param $tb i32) (param $lo i64) (param $hi i64)
    (local $cp i32)
    (if (i32.and (i64.eqz $hi) (i64.le_u $lo (i64.const 67108863)))
      (then
        (set $cp (i32.wrap_i64 $lo))
        (when
          (i32.or
            (i32.eq $cp $DC_START_ENCAP_BINARY)
            (i32.or
              (i32.eq $cp $DC_ESCAPE)
              (i32.or (i32.eq $cp $DC_EVALUATE_VALUE_AS_ATOM) (i32.eq $cp $DC_QUOTE_ATOM))))
          (call $tok_push_cp $tb $DC_ESCAPE))))
    (call $tok_push $tb $lo $hi))

  (func $tok_push_raw_atom (param $tb i32) (param $lo i64) (param $hi i64) (param $quote_list i32)
    (local $cp i32)
    (if (i32.and (i64.eqz $hi) (i64.le_u $lo (i64.const 67108863)))
      (then
        (set $cp (i32.wrap_i64 $lo))
        (when
          (i32.or
            (i32.eq $cp $DC_ESCAPE)
            (i32.or
              (i32.eq $cp $DC_START_ENCAP_BINARY)
              (i32.or
                (i32.eq $cp $DC_EVALUATE_VALUE_AS_ATOM)
                (i32.and
                  $quote_list
                  (i32.or (i32.eq $cp $DC_END_LIST) (i32.eq $cp $DC_LIST_SEP))))))
          (call $tok_push_cp $tb $DC_ESCAPE))))
    (call $tok_push $tb $lo $hi))

  (func $tok_push_ident_buf (param $tb i32) (param $b i32)
    (local $ptr i32)
    (local $len i32)
    (local $i   i32)
    (set $ptr (i32.load $b))
    (set $len (i32.load offset=4 $b))
    (call $tok_push_cp $tb $DC_BEGIN_IDENTIFIER)
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $len))
        (call $tok_push_cp $tb (i32.load8_u (i32.add $ptr $i)))
        (set $i (i32.add $i 1))
        (br $lp)))
    (call $tok_push_cp $tb $DC_END_IDENTIFIER))

  (func $tok_push_string_lit_ascii (param $tb i32) (param $b i32)
    (local $ptr i32)
    (local $len i32)
    (local $i   i32)
    (set $ptr (i32.load $b))
    (set $len (i32.load offset=4 $b))
    (call $tok_push_cp $tb $DC_BEGIN_LITERAL)
    (call $tok_push_cp $tb $DC_BEGIN_TYPE_DEF)
    (call $tok_push_cp $tb $DC_TYPE_STRING)
    (call $tok_push_cp $tb $DC_END_TYPE_DEF)
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $len))
        (call $tok_push_cp $tb (i32.load8_u (i32.add $ptr $i)))
        (set $i (i32.add $i 1))
        (br $lp)))
    (call $tok_push_cp $tb $DC_END_LITERAL))

  (func $is_comment_open_cp (param $cp i32) (result i32)
    (i32.or
      (i32.or (i32.eq $cp $DC_BEGIN_SL_COMMENT) (i32.eq $cp $DC_BEGIN_SL_COMMENT_NL))
      (i32.or (i32.eq $cp $DC_BEGIN_BLK_COMMENT) (i32.eq $cp $DC_BEGIN_BLK_COMMENT_NL))))

  (func $skip_escaped_atom_at (param $tb i32) (param $pos i32) (param $limit i32) (result i32)
    (local $cp  i32)
    (local $p1  i32)
    (local $stp i32)
    (local $nx  i32)
    (set $cp (call $tok_cp $tb $pos))
    (set $p1 (i32.add $pos 1))
    (if
      (i32.and
        (i32.eq $cp $DC_QUOTE_ATOM)
        (i32.and (i32.lt_u $p1 $limit) (i32.eq (call $tok_cp $tb $p1) $DC_ESCAPE)))
      (then (set $stp 3))
      (else (set $stp 2)))
    (set $nx (i32.add $pos $stp))
    (if (result i32) (i32.gt_u $nx $limit) (then (get $limit)) (else (get $nx))))

  (func $skip_all_comments (param $tb i32) (param $pos i32) (result i32)
    (local $n        i32)
    (local $i        i32)
    (local $cp       i32)
    (local $close_cp i32)
    (local $closed   i32)
    (set $n (call $tok_count $tb))
    (set $i $pos)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_BEGIN_SL_COMMENT) (i32.eq $cp $DC_BEGIN_SL_COMMENT_NL))
          (then (set $close_cp $DC_END_SL_COMMENT))
          (else
            (if (i32.or (i32.eq $cp $DC_BEGIN_BLK_COMMENT) (i32.eq $cp $DC_BEGIN_BLK_COMMENT_NL))
              (then (set $close_cp $DC_END_BLK_COMMENT))
              (else (return $i)))))
        (set $i (i32.add $i 1))
        (set $closed 0)
        (block $cdone
          (loop $clp
            (br_if $cdone (i32.ge_u $i $n))
            (set $cp (call $tok_cp $tb $i))
            (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
              (then (set $i (call $skip_escaped_atom_at $tb $i $n)))
              (else
                (set $i (i32.add $i 1))
                (when (i32.eq $cp $close_cp)
                  (set $closed 1)
                  (br $cdone))))
            (br $clp)))
        (when (i32.eqz $closed) (return $i))
        (br $lp)))
    (get $i))

  (func $strip_leading_comments (param $tb i32) (result i32)
    (local $p i32)
    (set $p (call $skip_all_comments $tb 0))
    (if (result i32) (i32.eqz $p)
      (then (get $tb))
      (else (call $tok_slice $tb $p (call $tok_count $tb)))))

  (func $skip_unescaped_until (param $tb i32) (param $pos i32) (param $close_cp i32) (result i32)
    (local $n  i32)
    (local $i  i32)
    (local $cp i32)
    (set $n (call $tok_count $tb))
    (set $i (i32.add $pos 1))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then (set $i (call $skip_escaped_atom_at $tb $i $n)))
          (else
            (set $i (i32.add $i 1))
            (when (i32.eq $cp $close_cp) (return $i))))
        (br $lp)))
    (get $i))

  (func $skip_balanced_frame (param $tb i32) (param $pos i32) (param $open_cp i32) (param $close_cp i32) (result i32)
    (local $n     i32)
    (local $i     i32)
    (local $depth i32)
    (local $cp    i32)
    (when (i32.or (i32.eq $open_cp $DC_BEGIN_LITERAL) (i32.eq $open_cp $DC_BEGIN_IDENTIFIER))
      (return (call $skip_unescaped_until $tb $pos $close_cp)))
    (set $n (call $tok_count $tb))
    (set $i (i32.add $pos 1))
    (set $depth 1)
    (block $done
      (loop $lp
        (br_if $done (i32.or (i32.ge_u $i $n) (i32.eqz $depth)))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then (set $i (call $skip_escaped_atom_at $tb $i $n)))
          (else
            (if (i32.eq $cp $open_cp)
              (then
                (set $depth (i32.add $depth 1))
                (set $i (i32.add $i 1)))
              (else
                (if (i32.eq $cp $close_cp)
                  (then
                    (set $depth (i32.sub $depth 1))
                    (set $i (i32.add $i 1)))
                  (else
                    (if (i32.eq $cp $DC_START_ENCAP_BINARY)
                      (then
                        (set $i (i32.add $i 1))
                        (block $bdone
                          (loop $blp
                            (br_if $bdone (i32.ge_u $i $n))
                            (set $cp (call $tok_cp $tb $i))
                            (set $i (i32.add $i 1))
                            (br_if $bdone (i32.eq $cp $DC_END_ENCAP_BINARY))
                            (br $blp))))
                      (else
                        (if (call $is_comment_open_cp $cp)
                          (then (set $i (call $skip_all_comments $tb $i)))
                          (else
                            (if (i32.eq $cp $DC_BEGIN_LITERAL)
                              (then (set $i (call $skip_unescaped_until $tb $i $DC_END_LITERAL)))
                              (else
                                (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                                  (then (set $i (call $skip_unescaped_until $tb $i $DC_END_IDENTIFIER)))
                                  (else (set $i (i32.add $i 1))))))))))))))))
        (br $lp)))
    (get $i))

  ;; Reads `[255 | 2239 255?]? <atom>` at `$pos` in `$tb`.
  ;; Returns `1` on success, setting `$ret_i64_lo`, `$ret_i64_hi`, and `$ret_i32_a = next_pos`.
  (func $read_tok_atom (param $tb i32) (param $pos i32) (result i32)
    (local $n  i32)
    (local $cp i32)
    (local $p1 i32)
    (local $p2 i32)
    (set $n (call $tok_count $tb))
    (when (i32.ge_u $pos $n) (return 0))
    (set $cp (call $tok_cp $tb $pos))
    (when (i32.eq $cp $DC_ESCAPE)
      (set $p1 (i32.add $pos 1))
      (when (i32.ge_u $p1 $n) (return 0))
      (global.set $ret_i64_lo (call $tok_lo $tb $p1))
      (global.set $ret_i64_hi (call $tok_hi $tb $p1))
      (global.set $ret_i32_a (i32.add $p1 1))
      (return 1))
    (when (i32.eq $cp $DC_QUOTE_ATOM)
      (set $p1 (i32.add $pos 1))
      (when (i32.ge_u $p1 $n) (return 0))
      (if (i32.eq (call $tok_cp $tb $p1) $DC_ESCAPE)
        (then
          (set $p2 (i32.add $pos 2))
          (when (i32.ge_u $p2 $n) (return 0))
          (global.set $ret_i64_lo (call $tok_lo $tb $p2))
          (global.set $ret_i64_hi (call $tok_hi $tb $p2))
          (global.set $ret_i32_a (i32.add $p2 1))
          (return 1))
        (else
          (global.set $ret_i64_lo (call $tok_lo $tb $p1))
          (global.set $ret_i64_hi (call $tok_hi $tb $p1))
          (global.set $ret_i32_a (i32.add $p1 1))
          (return 1))))
    (global.set $ret_i64_lo (call $tok_lo $tb $pos))
    (global.set $ret_i64_hi (call $tok_hi $tb $pos))
    (global.set $ret_i32_a (i32.add $pos 1))
    (i32.const 1))

  ;; Reads optional atom (`Dc 316` -> `$ret_i32_b = 0` absent; else `$ret_i32_b = 1` present).
  (func $read_tok_opt_atom (param $tb i32) (param $pos i32) (result i32)
    (when (i32.ge_u $pos (call $tok_count $tb)) (return 0))
    (when (i32.eq (call $tok_cp $tb $pos) $DC_OPTIONAL_ABSENT)
      (global.set $ret_i64_lo (i64.const 0))
      (global.set $ret_i64_hi (i64.const 0))
      (global.set $ret_i32_a (i32.add $pos 1))
      (global.set $ret_i32_b 0)
      (return 1))
    (when (i32.eqz (call $read_tok_atom $tb $pos)) (return 0))
    (global.set $ret_i32_b 1)
    (i32.const 1))

  ;; Reads raw `[atom_dc]` (`Dc 255` escapes following token; `Dc 616` rejected).
  ;; Returns `1` on success, setting `$ret_i64_lo`, `$ret_i64_hi`, `$ret_i32_a = next_pos`, `$ret_i32_b = escaped`.
  (func $consume_raw_atom (param $tb i32) (param $pos i32) (result i32)
    (local $n  i32)
    (local $cp i32)
    (local $p1 i32)
    (set $n (call $tok_count $tb))
    (when (i32.ge_u $pos $n) (return 0))
    (set $cp (call $tok_cp $tb $pos))
    (when (i32.eq $cp $DC_ESCAPE)
      (set $p1 (i32.add $pos 1))
      (when (i32.ge_u $p1 $n) (return 0))
      (global.set $ret_i64_lo (call $tok_lo $tb $p1))
      (global.set $ret_i64_hi (call $tok_hi $tb $p1))
      (global.set $ret_i32_a (i32.add $p1 1))
      (global.set $ret_i32_b 1)
      (return 1))
    (when (i32.eq $cp $DC_EVALUATE_VALUE_AS_ATOM) (return 0))
    (global.set $ret_i64_lo (call $tok_lo $tb $pos))
    (global.set $ret_i64_hi (call $tok_hi $tb $pos))
    (global.set $ret_i32_a (i32.add $pos 1))
    (global.set $ret_i32_b 0)
    (i32.const 1))

  ;; Reads `Dc 270 .. Dc 271` ASCII identifier at `$pos`.
  ;; Returns `1` on success, setting `$ret_i32_a = ascii_buf`, `$ret_i32_b = next_pos`.
  (func $read_ident_bytes (param $tb i32) (param $pos i32) (result i32)
    (local $n      i32)
    (local $i      i32)
    (local $cp     i32)
    (local $ch_lo  i64)
    (local $ch_hi  i64)
    (local $chars  i32)
    (set $n (call $tok_count $tb))
    (when (i32.or (i32.ge_u $pos $n) (i32.ne (call $tok_cp $tb $pos) $DC_BEGIN_IDENTIFIER))
      (return 0))
    (set $chars (call $buf_new 16))
    (set $i (i32.add $pos 1))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (when (i32.eq $cp $DC_END_IDENTIFIER)
          (global.set $ret_i32_a $chars)
          (global.set $ret_i32_b (i32.add $i 1))
          (return 1))
        (if (i32.eq $cp $DC_QUOTE_ATOM)
          (then
            (when (i32.ge_u (i32.add $i 1) $n) (return 0))
            (if (i32.eq (call $tok_cp $tb (i32.add $i 1)) $DC_ESCAPE)
              (then
                (when (i32.ge_u (i32.add $i 2) $n) (return 0))
                (set $ch_lo (call $tok_lo $tb (i32.add $i 2)))
                (set $ch_hi (call $tok_hi $tb (i32.add $i 2)))
                (set $i (i32.add $i 3)))
              (else
                (set $ch_lo (call $tok_lo $tb (i32.add $i 1)))
                (set $ch_hi (call $tok_hi $tb (i32.add $i 1)))
                (set $i (i32.add $i 2)))))
          (else
            (if (i32.eq $cp $DC_ESCAPE)
              (then
                (when (i32.ge_u (i32.add $i 1) $n) (return 0))
                (set $ch_lo (call $tok_lo $tb (i32.add $i 1)))
                (set $ch_hi (call $tok_hi $tb (i32.add $i 1)))
                (set $i (i32.add $i 2)))
              (else
                (set $ch_lo (call $tok_lo $tb $i))
                (set $ch_hi (call $tok_hi $tb $i))
                (set $i (i32.add $i 1))))))
        (when (i32.or (i64.ne $ch_hi (i64.const 0)) (i64.gt_u $ch_lo (i64.const 127)))
          (return 0))
        (call $buf_push_u8 $chars (i32.wrap_i64 $ch_lo))
        (br $lp)))
    (i32.const 0))

  ;; Reads `Dc 260 Dc 262 <typeDc> Dc 263 <escaped payload> Dc 261` at `$pos`.
  ;; Returns `1` on success, setting `$ret_i32_a = type_cp`, `$ret_i32_b = payload_tb`, `$ret_i32_c = next_pos`.
  (func $read_escaped_literal (param $tb i32) (param $pos i32) (result i32)
    (local $n       i32)
    (local $type_cp i32)
    (local $i       i32)
    (local $cp      i32)
    (local $out     i32)
    (set $n (call $tok_count $tb))
    (when (i32.gt_u (i32.add $pos 5) $n) (return 0))
    (when (i32.ne (call $tok_cp $tb $pos) $DC_BEGIN_LITERAL) (return 0))
    (when (i32.ne (call $tok_cp $tb (i32.add $pos 1)) $DC_BEGIN_TYPE_DEF) (return 0))
    (set $type_cp (call $tok_cp $tb (i32.add $pos 2)))
    (when (i32.ne (call $tok_cp $tb (i32.add $pos 3)) $DC_END_TYPE_DEF) (return 0))
    (set $out (call $tok_buf_new 16))
    (set $i (i32.add $pos 4))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (when (i32.eq $cp $DC_END_LITERAL)
          (global.set $ret_i32_a $type_cp)
          (global.set $ret_i32_b $out)
          (global.set $ret_i32_c (i32.add $i 1))
          (return 1))
        (if (i32.eq $cp $DC_QUOTE_ATOM)
          (then
            (when (i32.ge_u (i32.add $i 1) $n) (return 0))
            (if (i32.eq (call $tok_cp $tb (i32.add $i 1)) $DC_ESCAPE)
              (then
                (when (i32.ge_u (i32.add $i 2) $n) (return 0))
                (call $tok_push $out (call $tok_lo $tb (i32.add $i 2)) (call $tok_hi $tb (i32.add $i 2)))
                (set $i (i32.add $i 3)))
              (else
                (call $tok_push $out (call $tok_lo $tb (i32.add $i 1)) (call $tok_hi $tb (i32.add $i 1)))
                (set $i (i32.add $i 2)))))
          (else
            (if (i32.eq $cp $DC_ESCAPE)
              (then
                (when (i32.ge_u (i32.add $i 1) $n) (return 0))
                (call $tok_push $out (call $tok_lo $tb (i32.add $i 1)) (call $tok_hi $tb (i32.add $i 1)))
                (set $i (i32.add $i 2)))
              (else
                (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                (set $i (i32.add $i 1))))))
        (br $lp)))
    (i32.const 0))

  ;; Reads untyped `Dc 260 <payload> Dc 261` or typed `Dc 260 Dc 262 Dc 264 Dc 263 <payload> Dc 261`.
  ;; Returns `1` on success, setting `$ret_i32_a = payload_tb`, `$ret_i32_b = next_pos`.
  (func $read_string_literal_at (param $tb i32) (param $pos i32) (result i32)
    (local $n   i32)
    (local $i   i32)
    (local $cp  i32)
    (local $out i32)
    (set $n (call $tok_count $tb))
    (when (i32.or (i32.ge_u $pos $n) (i32.ne (call $tok_cp $tb $pos) $DC_BEGIN_LITERAL))
      (return 0))
    (when
      (i32.and
        (i32.lt_u (i32.add $pos 4) $n)
        (i32.eq (call $tok_cp $tb (i32.add $pos 1)) $DC_BEGIN_TYPE_DEF))
      (when (i32.eqz (call $read_escaped_literal $tb $pos)) (return 0))
      (when (i32.ne $ret_i32_a $DC_TYPE_STRING) (return 0))
      (global.set $ret_i32_a $ret_i32_b)
      (global.set $ret_i32_b $ret_i32_c)
      (return 1))
    (set $out (call $tok_buf_new 16))
    (set $i (i32.add $pos 1))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (when (i32.eq $cp $DC_END_LITERAL)
          (global.set $ret_i32_a $out)
          (global.set $ret_i32_b (i32.add $i 1))
          (return 1))
        (if (i32.eq $cp $DC_QUOTE_ATOM)
          (then
            (when (i32.ge_u (i32.add $i 1) $n) (return 0))
            (if (i32.eq (call $tok_cp $tb (i32.add $i 1)) $DC_ESCAPE)
              (then
                (when (i32.ge_u (i32.add $i 2) $n) (return 0))
                (call $tok_push $out (call $tok_lo $tb (i32.add $i 2)) (call $tok_hi $tb (i32.add $i 2)))
                (set $i (i32.add $i 3)))
              (else
                (call $tok_push $out (call $tok_lo $tb (i32.add $i 1)) (call $tok_hi $tb (i32.add $i 1)))
                (set $i (i32.add $i 2)))))
          (else
            (if (i32.eq $cp $DC_ESCAPE)
              (then
                (when (i32.ge_u (i32.add $i 1) $n) (return 0))
                (call $tok_push $out (call $tok_lo $tb (i32.add $i 1)) (call $tok_hi $tb (i32.add $i 1)))
                (set $i (i32.add $i 2)))
              (else
                (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                (set $i (i32.add $i 1))))))
        (br $lp)))
    (i32.const 0))

  (func $join_ns_segs (param $segs_b i32) (result i32)
    (local $n   i32)
    (local $i   i32)
    (local $seg i32)
    (local $out i32)
    (set $n (call $buf_count_i32 $segs_b))
    (set $out (call $buf_new 24))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (when (i32.gt_u $i 0) (call $buf_push_u8 $out 47)) ;; '/'
        (set $seg (call $buf_get_i32 $segs_b $i))
        (call $buf_push_bytes $out (i32.load $seg) (i32.load offset=4 $seg))
        (set $i (i32.add $i 1))
        (br $lp)))
    (get $out))

  (func $split_ns_key (param $key_b i32) (result i32)
    (local $ptr   i32)
    (local $n     i32)
    (local $start i32)
    (local $end   i32)
    (local $seg   i32)
    (local $out   i32)
    (set $ptr (i32.load $key_b))
    (set $n (i32.load offset=4 $key_b))
    (set $out (call $buf_new 16))
    (set $start 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $start $n))
        (set $end $start)
        (block $sdone
          (loop $slp
            (br_if $sdone (i32.ge_u $end $n))
            (br_if $sdone (i32.eq (i32.load8_u (i32.add $ptr $end)) 47))
            (set $end (i32.add $end 1))
            (br $slp)))
        (when (i32.gt_u $end $start)
          (set $seg (call $buf_new (i32.sub $end $start)))
          (call $buf_push_bytes $seg (i32.add $ptr $start) (i32.sub $end $start))
          (call $buf_push_i32 $out $seg))
        (set $start (i32.add $end 1))
        (br $lp)))
    (get $out))

  ;; Reads `Dc 1963` (`EM3 Module Path`, or legacy `Dc 511 f229 ... Dc 512`) segments at `$pos`.
  ;; Returns `1` on success, setting `$ret_i32_a = segs_buf`, `$ret_i32_b = next_pos`.
  (func $read_filepath_segs (param $tb i32) (param $pos i32) (result i32)
    (local $n       i32)
    (local $p       i32)
    (local $segs    i32)
    (local $cp      i32)
    (local $pay_tb  i32)
    (local $end_fn  i32)
    (local $seg_b   i32)
    (local $pi      i32)
    (local $pn      i32)
    (local $ch_lo   i64)
    (set $n (call $tok_count $tb))
    (set $p (call $skip_all_comments $tb $pos))
    (when (i32.ge_u (i32.add $p 1) $n) (return 0))
    (when (i32.eq (call $tok_cp $tb $p) $DC_EM3_MODULE_PATH)
      (set $p (call $skip_all_comments $tb (i32.add $p 1)))
      (when (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_LIST))
        (return 0))
      (set $p (call $skip_all_comments $tb (i32.add $p 1)))
      (if
        (i32.and
          (i32.lt_u (i32.add $p 2) $n)
          (i32.and
            (i32.eq (call $tok_cp $tb $p) $DC_BEGIN_TYPE_DEF)
            (i32.eq (call $tok_cp $tb (i32.add $p 2)) $DC_END_TYPE_DEF)))
        (then (set $p (i32.add $p 3)))
        (else
          (when (i32.and (i32.lt_u $p $n) (i32.eq (call $tok_cp $tb $p) $DC_TYPE_ANY))
            (set $p (i32.add $p 1)))))
      (set $segs (call $buf_new 16))
      (block $mdone
        (loop $mlp
          (set $p (call $skip_all_comments $tb $p))
          (when (i32.ge_u $p $n) (return 0))
          (set $cp (call $tok_cp $tb $p))
          (when (i32.eq $cp $DC_END_LIST)
            (set $p (i32.add $p 1))
            (br $mdone))
          (when (i32.eq $cp $DC_LIST_SEP)
            (set $p (call $skip_all_comments $tb (i32.add $p 1))))
          (when (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_EM3_MODULE_NAME))
            (return 0))
          (when (i32.eqz (call $read_escaped_literal $tb (i32.add $p 1))) (return 0))
          (when (i32.ne $ret_i32_a $DC_TYPE_STRING) (return 0))
          (set $pay_tb $ret_i32_b)
          (set $end_fn $ret_i32_c)
          (set $pn (call $tok_count $pay_tb))
          (set $seg_b (call $buf_new (i32.add $pn 4)))
          (set $pi 0)
          (block $mpdone
            (loop $mplp
              (br_if $mpdone (i32.ge_u $pi $pn))
              (set $ch_lo (call $tok_lo $pay_tb $pi))
              (when (i32.and (i64.eqz (call $tok_hi $pay_tb $pi)) (i64.le_u $ch_lo (i64.const 255)))
                (call $buf_push_u8 $seg_b (i32.wrap_i64 $ch_lo)))
              (set $pi (i32.add $pi 1))
              (br $mplp)))
          (call $buf_push_i32 $segs $seg_b)
          (set $p $end_fn)
          (br $mlp)))
      (when (i32.eqz (call $buf_count_i32 $segs)) (return 0))
      (global.set $ret_i32_a $segs)
      (global.set $ret_i32_b $p)
      (return 1))
    (when
      (i32.or
        (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_FORMAT_REPR)
        (i32.ne (call $tok_cp $tb (i32.add $p 1)) $FMT_FILEPATH))
      (return 0))
    (set $p (call $skip_all_comments $tb (i32.add $p 2)))
    (when (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_LIST))
      (return 0))
    (set $p (call $skip_all_comments $tb (i32.add $p 1)))
    (when
      (i32.and
        (i32.lt_u (i32.add $p 1) $n)
        (i32.and
          (i32.eq (call $tok_cp $tb $p) $DC_TYPE_INTERSECTION)
          (i32.eq (call $tok_cp $tb (i32.add $p 1)) $FMT_FILENAME)))
      (set $p (i32.add $p 2))
      (when (i32.and (i32.lt_u $p $n) (i32.eq (call $tok_cp $tb $p) $DC_FILE_PATH_DELIM))
        (set $p (i32.add $p 1))))
    (set $segs (call $buf_new 16))
    (block $done
      (loop $lp
        (set $p (call $skip_all_comments $tb $p))
        (when (i32.ge_u $p $n) (return 0))
        (set $cp (call $tok_cp $tb $p))
        (when (i32.eq $cp $DC_END_LIST)
          (set $p (i32.add $p 1))
          (br $done))
        (when (i32.eq $cp $DC_FILE_PATH_DELIM)
          (set $p (call $skip_all_comments $tb (i32.add $p 1))))
        (when (i32.ge_u (i32.add $p 1) $n) (return 0))
        (when
          (i32.or
            (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_FORMAT_REPR)
            (i32.ne (call $tok_cp $tb (i32.add $p 1)) $FMT_FILENAME))
          (return 0))
        (when (i32.eqz (call $read_escaped_literal $tb (i32.add $p 2))) (return 0))
        (when (i32.ne $ret_i32_a $DC_TYPE_STRING) (return 0))
        (set $pay_tb $ret_i32_b)
        (set $end_fn (call $skip_all_comments $tb $ret_i32_c))
        (when (i32.or (i32.ge_u $end_fn $n) (i32.ne (call $tok_cp $tb $end_fn) $DC_END_FORMAT_REPR))
          (return 0))
        (set $pn (call $tok_count $pay_tb))
        (set $seg_b (call $buf_new (i32.add $pn 4)))
        (set $pi 0)
        (block $pdone
          (loop $plp
            (br_if $pdone (i32.ge_u $pi $pn))
            (set $ch_lo (call $tok_lo $pay_tb $pi))
            (when (i32.and (i64.eqz (call $tok_hi $pay_tb $pi)) (i64.le_u $ch_lo (i64.const 255)))
              (call $buf_push_u8 $seg_b (i32.wrap_i64 $ch_lo)))
            (set $pi (i32.add $pi 1))
            (br $plp)))
        (call $buf_push_i32 $segs $seg_b)
        (set $p (i32.add $end_fn 1))
        (br $lp)))
    (when (i32.eqz (call $buf_count_i32 $segs)) (return 0))
    (set $p (call $skip_all_comments $tb $p))
    (when (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_END_FORMAT_REPR))
      (return 0))
    (global.set $ret_i32_a $segs)
    (global.set $ret_i32_b (i32.add $p 1))
    (i32.const 1))

  ;; Encodes `segs_b` into `Dc 1963` (`hdr_mode` `0`=`262 275 263`, `1`=`275`) or legacy `Dc 511 f229` (`hdr_mode` `2..=4`).
  (func $encode_filepath_variant (param $segs_b i32) (param $ids_tb i32) (param $seg_mode i32) (param $hdr_mode i32) (result i32)
    (local $n    i32)
    (local $i    i32)
    (local $out  i32)
    (local $seg  i32)
    (local $sid  i64)
    (local $lhm  i32)
    (set $n (call $buf_count_i32 $segs_b))
    (set $out (call $tok_buf_new 32))
    (when (i32.lt_u $hdr_mode 2)
      (call $tok_push_cp $out $DC_EM3_MODULE_PATH)
      (call $tok_push_cp $out $DC_BEGIN_LIST)
      (if (i32.eqz $hdr_mode)
        (then
          (call $tok_push_cp $out $DC_BEGIN_TYPE_DEF)
          (call $tok_push_cp $out $DC_TYPE_ANY)
          (call $tok_push_cp $out $DC_END_TYPE_DEF))
        (else
          (call $tok_push_cp $out $DC_TYPE_ANY)))
      (set $i 0)
      (block $mdone
        (loop $mlp
          (br_if $mdone (i32.ge_u $i $n))
          (when (i32.gt_u $i 0) (call $tok_push_cp $out $DC_LIST_SEP))
          (call $tok_push_cp $out $DC_EM3_MODULE_NAME)
          (set $seg (call $buf_get_i32 $segs_b $i))
          (set $sid (i64.const 0))
          (when $ids_tb
            (when (i32.lt_u $i (call $tok_count $ids_tb))
              (set $sid (call $tok_lo $ids_tb $i))))
          (if (i32.and (i32.eq $seg_mode 1) (i64.gt_u $sid (i64.const 0)))
            (then (call $tok_push_u64 $out $sid))
            (else
              (if (i32.and (i32.eq $seg_mode 2) (i64.gt_u $sid (i64.const 0)))
                (then
                  (call $tok_push_cp $out $DC_BEGIN_LITERAL)
                  (call $tok_push_cp $out $DC_BEGIN_TYPE_DEF)
                  (call $tok_push_cp $out $DC_TYPE_STRING)
                  (call $tok_push_cp $out $DC_END_TYPE_DEF)
                  (call $tok_push_u64 $out $sid)
                  (call $tok_push_cp $out $DC_END_LITERAL))
                (else
                  (call $tok_push_string_lit_ascii $out $seg)))))
          (set $i (i32.add $i 1))
          (br $mlp)))
      (call $tok_push_cp $out $DC_END_LIST)
      (return $out))
    (set $lhm (i32.sub $hdr_mode 2))
    (call $tok_push_cp $out $DC_BEGIN_FORMAT_REPR)
    (call $tok_push_cp $out $FMT_FILEPATH)
    (call $tok_push_cp $out $DC_BEGIN_LIST)
    (when (i32.lt_u $lhm 2)
      (call $tok_push_cp $out $DC_TYPE_INTERSECTION)
      (call $tok_push_cp $out $FMT_FILENAME))
    (when (i32.eqz $lhm)
      (call $tok_push_cp $out $DC_FILE_PATH_DELIM))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (when (i32.gt_u $i 0) (call $tok_push_cp $out $DC_FILE_PATH_DELIM))
        (call $tok_push_cp $out $DC_BEGIN_FORMAT_REPR)
        (call $tok_push_cp $out $FMT_FILENAME)
        (set $seg (call $buf_get_i32 $segs_b $i))
        (set $sid (i64.const 0))
        (when $ids_tb
          (when (i32.lt_u $i (call $tok_count $ids_tb))
            (set $sid (call $tok_lo $ids_tb $i))))
        (if (i32.and (i32.eq $seg_mode 1) (i64.gt_u $sid (i64.const 0)))
          (then (call $tok_push_u64 $out $sid))
          (else
            (if (i32.and (i32.eq $seg_mode 2) (i64.gt_u $sid (i64.const 0)))
              (then
                (call $tok_push_cp $out $DC_BEGIN_LITERAL)
                (call $tok_push_cp $out $DC_BEGIN_TYPE_DEF)
                (call $tok_push_cp $out $DC_TYPE_STRING)
                (call $tok_push_cp $out $DC_END_TYPE_DEF)
                (call $tok_push_u64 $out $sid)
                (call $tok_push_cp $out $DC_END_LITERAL))
              (else
                (call $tok_push_string_lit_ascii $out $seg)))))
        (call $tok_push_cp $out $DC_END_FORMAT_REPR)
        (set $i (i32.add $i 1))
        (br $lp)))
    (call $tok_push_cp $out $DC_END_LIST)
    (call $tok_push_cp $out $DC_END_FORMAT_REPR)
    (get $out))

  (func $skip_token_dc_type (param $tb i32) (param $pos i32) (result i32)
    (local $n    i32)
    (local $i    i32)
    (local $need i32)
    (local $cp   i32)
    (set $n (call $tok_count $tb))
    (set $i $pos)
    (set $need 1)
    (block $done
      (loop $lp
        (br_if $done (i32.or (i32.ge_u $i $n) (i32.eqz $need)))
        (set $i (call $skip_all_comments $tb $i))
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if
          (i32.or
            (i32.or (i32.eq $cp $DC_STAGEL_LIST_TYPE) (i32.eq $cp $DC_STAGEL_BUF_TYPE))
            (i32.or (i32.eq $cp $DC_TYPE_OPTION) (i32.eq $cp $DC_TYPE_RESULT)))
          (then (set $i (i32.add $i 1)))
          (else
            (if (i32.eq $cp $DC_BEGIN_TYPE_DEF)
              (then
                (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_TYPE_DEF $DC_END_TYPE_DEF))
                (set $need (i32.sub $need 1)))
              (else
                (if (i32.eq $cp $DC_TYPE_TUPLE)
                  (then
                    (set $i (call $skip_balanced_frame $tb (i32.add $i 1) $DC_BEGIN_LIST $DC_END_LIST))
                    (set $need (i32.sub $need 1)))
                  (else
                    (if (i32.or (i32.eq $cp $DC_TYPE_STRUCT) (i32.eq $cp $DC_TYPE_NOMINAL))
                      (then
                        (set $i (i32.add $i 1))
                        (when (i32.lt_u $i $n)
                          (if (i32.eq (call $tok_cp $tb $i) $DC_BEGIN_IDENTIFIER)
                            (then
                              (when (call $read_ident_bytes $tb $i)
                                (set $i $ret_i32_b)))
                            (else
                              (when (call $read_tok_atom $tb $i)
                                (set $i $ret_i32_a)))))
                        (set $need (i32.sub $need 1)))
                      (else
                        (set $i (i32.add $i 1))
                        (set $need (i32.sub $need 1))))))))))
        (br $lp)))
    (get $i))

  (func $is_stager_cp (param $cp i32) (param $treat_lit260 i32) (param $prev_was_dc6 i32) (result i32)
    (when (i32.lt_s $cp 0) (return 0))
    (when (i32.and (i32.ge_u $cp $DC_BEGIN_STAGER_MODULE) (i32.le_u $cp $DC_ERROR_TAG_VAL)) (return 1))
    (when (i32.and (i32.ge_u $cp $DC_BEGIN_MATCH) (i32.le_u $cp $DC_PROPAGATE_OP)) (return 1))
    (when (i32.and (i32.ge_u $cp $DC_GET_NAMED_FIELD_OP) (i32.le_u $cp $DC_BYTE_LEN_OP)) (return 1))
    (when (i32.and (i32.ge_u $cp $DC_MAKE_RAT_OP) (i32.le_u $cp $DC_SEQ_IMPLODE_OP)) (return 1))
    (when (i32.and (i32.ge_u $cp $DC_TYPE_OPTION) (i32.le_u $cp $DC_TYPE_NOMINAL)) (return 1))
    (when
      (i32.or
        (i32.eq $cp $DC_TYPE_STRING)
        (i32.or (i32.eq $cp $DC_PARAM_SLURPY) (i32.eq $cp $DC_TYPE_ATOM_DC)))
      (return 1))
    (when (i32.and $treat_lit260 (i32.eq $cp $DC_BEGIN_LITERAL)) (return 1))
    (when
      (i32.or
        (i32.or (i32.eq $cp $FMT_U128) (i32.eq $cp $FMT_I128))
        (i32.or (i32.eq $cp $FMT_RATIONAL) (i32.eq $cp $FMT_DC_MIXED)))
      (return 1))
    (i32.and (i32.eqz $prev_was_dc6) (i32.eq $cp $FMT_INTEGER)))

  (func $raw_tokens_have_stager_marker (param $tb i32) (result i32)
    (local $n     i32)
    (local $i     i32)
    (local $prev6 i32)
    (local $cp    i32)
    (set $n (call $tok_count $tb))
    (set $i 0)
    (set $prev6 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.eq $cp $DC_ESCAPE)
          (then
            (set $i (i32.add $i 2))
            (set $prev6 0))
          (else
            (when (i32.eq $cp $DC_QUOTE_ATOM) (return 1))
            (if (call $is_comment_open_cp $cp)
              (then
                (set $i (call $skip_all_comments $tb $i))
                (set $prev6 0))
              (else
                (if (i32.eq $cp $DC_START_ENCAP_BINARY)
                  (then
                    (set $i (i32.add $i 1))
                    (block $bdone
                      (loop $blp
                        (br_if $bdone (i32.ge_u $i $n))
                        (set $cp (call $tok_cp $tb $i))
                        (set $i (i32.add $i 1))
                        (br_if $bdone (i32.eq $cp $DC_END_ENCAP_BINARY))
                        (br $blp)))
                    (set $prev6 0))
                  (else
                    (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                      (then
                        (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_IDENTIFIER $DC_END_IDENTIFIER))
                        (set $prev6 0))
                      (else
                        (if (i32.eq $cp $DC_BEGIN_LITERAL)
                          (then
                            (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_LITERAL $DC_END_LITERAL))
                            (set $prev6 0))
                          (else
                            (when (call $is_stager_cp $cp 0 $prev6) (return 1))
                            (set $prev6 (i32.eq $cp $DC_BEGIN_NUMBER))
                            (set $i (i32.add $i 1))))))))))))
        (br $lp)))
    (i32.const 0))

  ;; Scans `$tb[$start .. $end)` for external Dc symbol references -> `$tok_buf` of 128-bit IDs.
  (func $scan_dc_refs_in_range (param $tb i32) (param $start i32) (param $end i32) (result i32)
    (local $refs    i32)
    (local $i       i32)
    (local $cp      i32)
    (local $hcp     i32)
    (local $t_start i32)
    (local $t_end   i32)
    (local $t_refs  i32)
    (set $refs (call $tok_buf_new 16))
    (set $i $start)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $end))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then (set $i (call $skip_escaped_atom_at $tb $i $end)))
          (else
            (if (call $is_comment_open_cp $cp)
              (then
                (set $i (call $skip_all_comments $tb $i))
                (when (i32.gt_u $i $end) (set $i $end)))
              (else
                (if (i32.eq $cp $DC_START_ENCAP_BINARY)
                  (then
                    (set $i (i32.add $i 1))
                    (block $bdone
                      (loop $blp
                        (br_if $bdone (i32.ge_u $i $end))
                        (set $cp (call $tok_cp $tb $i))
                        (set $i (i32.add $i 1))
                        (br_if $bdone (i32.eq $cp $DC_END_ENCAP_BINARY))
                        (br $blp))))
                  (else
                    (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                      (then
                        (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_IDENTIFIER $DC_END_IDENTIFIER))
                        (when (i32.gt_u $i $end) (set $i $end)))
                      (else
                        (if (i32.eq $cp $DC_BEGIN_LITERAL)
                          (then
                            (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_LITERAL $DC_END_LITERAL))
                            (when (i32.gt_u $i $end) (set $i $end)))
                          (else
                            (if (i32.eq $cp $DC_BEGIN_ROUTINE_CALL)
                              (then
                                (set $i (call $skip_all_comments $tb (i32.add $i 1)))
                                (when (i32.lt_u $i $end)
                                  (set $hcp (call $tok_cp $tb $i))
                                  (if (i32.eq $hcp $DC_BEGIN_ROUTINE)
                                    (then (set $i (i32.add $i 1)))
                                    (else
                                      (when (i32.ne $hcp $DC_BEGIN_IDENTIFIER)
                                        (when (call $read_tok_atom $tb $i)
                                          (when
                                            (i32.eqz
                                              (i32.and
                                                (i64.eqz $ret_i64_hi)
                                                (i32.or
                                                  (i64.eq $ret_i64_lo (i64.const 1116354))
                                                  (i64.eq $ret_i64_lo (i64.const 1114711)))))
                                            (call $tok_push $refs $ret_i64_lo $ret_i64_hi))
                                          (set $i $ret_i32_a)))))))
                              (else
                                (if
                                  (i32.or
                                    (i32.or (i32.eq $cp $DC_TYPE_STRUCT) (i32.eq $cp $DC_TYPE_NOMINAL))
                                    (i32.or
                                      (i32.or (i32.eq $cp $DC_BEGIN_POS_STRUCT_VAL) (i32.eq $cp $DC_BEGIN_NAMED_STRUCT_VAL))
                                      (i32.or (i32.eq $cp $DC_ENUM_VARIANT_VAL) (i32.eq $cp $DC_USE_IMPORT_ITEM))))
                                  (then
                                    (set $i (i32.add $i 1))
                                    (when (i32.and (i32.lt_u $i $end) (i32.ne (call $tok_cp $tb $i) $DC_BEGIN_IDENTIFIER))
                                      (when (call $read_tok_atom $tb $i)
                                        (call $tok_push $refs $ret_i64_lo $ret_i64_hi)
                                        (set $i $ret_i32_a))))
                                  (else
                                    (if (i32.eq $cp $DC_TYPED_VALUE_REF)
                                      (then
                                        (set $i (i32.add $i 1))
                                        (when (i32.lt_u $i $end)
                                          (if (i32.eq (call $tok_cp $tb $i) $DC_OPTIONAL_ABSENT)
                                            (then (set $i (i32.add $i 1)))
                                            (else
                                              (set $t_start $i)
                                              (set $t_end (call $skip_token_dc_type $tb $t_start))
                                              (set $t_refs (call $scan_dc_refs_in_range $tb $t_start $t_end))
                                              (call $tok_extend $refs $t_refs)
                                              (set $i $t_end)))
                                          (when (i32.and (i32.lt_u $i $end) (i32.ne (call $tok_cp $tb $i) $DC_BEGIN_IDENTIFIER))
                                            (when (call $read_tok_atom $tb $i)
                                              (call $tok_push $refs $ret_i64_lo $ret_i64_hi)
                                              (set $i $ret_i32_a)))))
                                      (else (set $i (i32.add $i 1))))))))))))))))))
        (br $lp)))
    (get $refs))

  ;; Scans local declaration Dc IDs inside `$tb[$start .. $end)`.
  ;; Returns `$locs_tb`, setting `$ret_i32_b = uses_stager`.
  (func $collect_local_dcs_and_stager_flag (param $tb i32) (param $start i32) (param $end i32) (result i32)
    (local $locs  i32)
    (local $is_sr i32)
    (local $prev6 i32)
    (local $i     i32)
    (local $cp    i32)
    (local $p     i32)
    (set $locs (call $tok_buf_new 8))
    (set $is_sr 0)
    (set $prev6 0)
    (set $i $start)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $end))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then
            (when (i32.eq $cp $DC_QUOTE_ATOM) (set $is_sr 1))
            (set $i (call $skip_escaped_atom_at $tb $i $end))
            (set $prev6 0))
          (else
            (if (call $is_comment_open_cp $cp)
              (then
                (set $i (call $skip_all_comments $tb $i))
                (set $prev6 0))
              (else
                (if (i32.eq $cp $DC_START_ENCAP_BINARY)
                  (then
                    (set $i (i32.add $i 1))
                    (block $bdone
                      (loop $blp
                        (br_if $bdone (i32.ge_u $i $end))
                        (set $cp (call $tok_cp $tb $i))
                        (set $i (i32.add $i 1))
                        (br_if $bdone (i32.eq $cp $DC_END_ENCAP_BINARY))
                        (br $blp)))
                    (set $prev6 0))
                  (else
                    (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                      (then
                        (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_IDENTIFIER $DC_END_IDENTIFIER))
                        (set $prev6 0))
                      (else
                        (if (i32.eq $cp $DC_BEGIN_LITERAL)
                          (then
                            (set $is_sr 1)
                            (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_LITERAL $DC_END_LITERAL))
                            (set $prev6 0))
                          (else
                            (when (call $is_stager_cp $cp 0 $prev6) (set $is_sr 1))
                            (if (i32.or (i32.eq $cp $DC_DECLARE_CONST) (i32.eq $cp $DC_DECLARE_PUB))
                              (then
                                (set $p (i32.add $i 1))
                                (when (i32.and (i32.lt_u $p $end) (i32.ne (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT))
                                  (when (call $read_tok_atom $tb $p)
                                    (call $tok_push $locs $ret_i64_lo $ret_i64_hi))))
                              (else
                                (if
                                  (i32.or
                                    (i32.or (i32.eq $cp $DC_BEGIN_ROUTINE_DECL) (i32.eq $cp $DC_BEGIN_POS_STRUCT_DECL))
                                    (i32.or (i32.eq $cp $DC_BEGIN_NAMED_STRUCT_DECL) (i32.eq $cp $DC_BEGIN_ENUM_DECL)))
                                  (then
                                    (set $p (i32.add $i 2))
                                    (when (i32.and (i32.lt_u $p $end) (i32.ne (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT))
                                      (when (call $read_tok_atom $tb $p)
                                        (call $tok_push $locs $ret_i64_lo $ret_i64_hi))))
                                  (else
                                    (when (i32.eq $cp $DC_DECLARE_BRAND_TYPE)
                                      (set $p (i32.add $i 3))
                                      (when (i32.and (i32.lt_u $p $end) (i32.ne (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT))
                                        (when (call $read_tok_atom $tb $p)
                                          (call $tok_push $locs $ret_i64_lo $ret_i64_hi))))))))
                            (set $prev6 (i32.eq $cp $DC_BEGIN_NUMBER))
                            (set $i (i32.add $i 1))))))))))))
        (br $lp)))
    (global.set $ret_i32_b $is_sr)
    (get $locs))

  (func $tokens_raw_range_has_2577 (param $tb i32) (param $start i32) (param $end i32) (result i32)
    (local $i  i32)
    (local $cp i32)
    (set $i $start)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $end))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then (set $i (call $skip_escaped_atom_at $tb $i $end)))
          (else
            (when (i32.eq $cp $DC_STAGEL_BUF_TYPE) (return 1))
            (if (call $is_comment_open_cp $cp)
              (then (set $i (call $skip_all_comments $tb $i)))
              (else
                (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                  (then (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_IDENTIFIER $DC_END_IDENTIFIER)))
                  (else
                    (if (i32.eq $cp $DC_BEGIN_LITERAL)
                      (then (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_LITERAL $DC_END_LITERAL)))
                      (else
                        (if (i32.eq $cp $DC_START_ENCAP_BINARY)
                          (then
                            (set $i (i32.add $i 1))
                            (block $bdone
                              (loop $blp
                                (br_if $bdone (i32.ge_u $i $end))
                                (set $cp (call $tok_cp $tb $i))
                                (set $i (i32.add $i 1))
                                (br_if $bdone (i32.eq $cp $DC_END_ENCAP_BINARY))
                                (br $blp))))
                          (else (set $i (i32.add $i 1))))))))))))
        (br $lp)))
    (i32.const 0))

  (func $tokens_has_buf_dc (param $tb i32) (param $start i32) (param $end i32) (result i32)
    (local $i     i32)
    (local $cp    i32)
    (local $p     i32)
    (local $t_end i32)
    (local $stop  i32)
    (set $i (call $skip_all_comments $tb $start))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $end))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then (set $i (call $skip_escaped_atom_at $tb $i $end)))
          (else
            (if (call $is_comment_open_cp $cp)
              (then (set $i (call $skip_all_comments $tb $i)))
              (else
                (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                  (then (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_IDENTIFIER $DC_END_IDENTIFIER)))
                  (else
                    (if (i32.eq $cp $DC_BEGIN_LITERAL)
                      (then (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_LITERAL $DC_END_LITERAL)))
                      (else
                        (if (i32.eq $cp $DC_START_ENCAP_BINARY)
                          (then
                            (set $i (i32.add $i 1))
                            (block $bdone
                              (loop $blp
                                (br_if $bdone (i32.ge_u $i $end))
                                (set $cp (call $tok_cp $tb $i))
                                (set $i (i32.add $i 1))
                                (br_if $bdone (i32.eq $cp $DC_END_ENCAP_BINARY))
                                (br $blp))))
                          (else
                            (if (i32.eq $cp $DC_BEGIN_ROUTINE_DECL)
                              (then
                                (set $p (i32.add $i 2))
                                (when (call $read_tok_opt_atom $tb $p) (set $p $ret_i32_a))
                                (set $t_end (call $skip_token_dc_type $tb $p))
                                (set $stop (if (result i32) (i32.lt_u $t_end $end) (then (get $t_end)) (else (get $end))))
                                (when (call $tokens_raw_range_has_2577 $tb $p $stop) (return 1))
                                (set $p $t_end)
                                (when (i32.and (i32.lt_u $p $end) (i32.eq (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER))
                                  (when (call $read_ident_bytes $tb $p) (set $p $ret_i32_b)))
                                (block $pdone
                                  (loop $plp
                                    (set $p (call $skip_all_comments $tb $p))
                                    (br_if $pdone (i32.ge_u $p $end))
                                    (set $cp (call $tok_cp $tb $p))
                                    (if (i32.eq $cp $DC_PARAM_SLURPY)
                                      (then (set $p (call $skip_all_comments $tb (i32.add $p 1))))
                                      (else (br_if $pdone (i32.ne $cp $DC_ROUTINE_PARAM))))
                                    (br_if $pdone (i32.or (i32.ge_u $p $end) (i32.ne (call $tok_cp $tb $p) $DC_ROUTINE_PARAM)))
                                    (set $p (i32.add $p 1))
                                    (set $t_end (call $skip_token_dc_type $tb $p))
                                    (set $stop (if (result i32) (i32.lt_u $t_end $end) (then (get $t_end)) (else (get $end))))
                                    (when (call $tokens_raw_range_has_2577 $tb $p $stop) (return 1))
                                    (set $p $t_end)
                                    (when (i32.and (i32.lt_u $p $end) (i32.eq (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER))
                                      (when (call $read_ident_bytes $tb $p) (set $p $ret_i32_b)))
                                    (br $plp)))
                                (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_ROUTINE_DECL $DC_END_ROUTINE_DECL)))
                              (else
                                (if (i32.eq $cp $DC_BEGIN_ROUTINE)
                                  (then (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_ROUTINE $DC_END_ROUTINE)))
                                  (else
                                    (if (i32.or (i32.eq $cp $DC_DECLARE_CONST) (i32.eq $cp $DC_DECLARE_PUB))
                                      (then
                                        (set $p (i32.add $i 1))
                                        (when (call $read_tok_opt_atom $tb $p) (set $p $ret_i32_a))
                                        (set $t_end (call $skip_token_dc_type $tb $p))
                                        (set $stop (if (result i32) (i32.lt_u $t_end $end) (then (get $t_end)) (else (get $end))))
                                        (when (call $tokens_raw_range_has_2577 $tb $p $stop) (return 1))
                                        (set $i $t_end))
                                      (else
                                        (if (i32.eq $cp $DC_DECLARE_BRAND_TYPE)
                                          (then
                                            (set $p (i32.add $i 3))
                                            (when (call $read_tok_opt_atom $tb $p) (set $p $ret_i32_a))
                                            (set $t_end (call $skip_token_dc_type $tb $p))
                                            (set $stop (if (result i32) (i32.lt_u $t_end $end) (then (get $t_end)) (else (get $end))))
                                            (when (call $tokens_raw_range_has_2577 $tb $p $stop) (return 1))
                                            (set $i $t_end))
                                          (else
                                            (if (i32.eq $cp $DC_BEGIN_POS_STRUCT_DECL)
                                              (then
                                                (set $t_end (call $skip_balanced_frame $tb $i $DC_BEGIN_POS_STRUCT_DECL $DC_END_POS_STRUCT_DECL))
                                                (set $stop (if (result i32) (i32.lt_u $t_end $end) (then (get $t_end)) (else (get $end))))
                                                (when (call $tokens_raw_range_has_2577 $tb $i $stop) (return 1))
                                                (set $i $t_end))
                                              (else
                                                (if (i32.eq $cp $DC_BEGIN_NAMED_STRUCT_DECL)
                                                  (then
                                                    (set $t_end (call $skip_balanced_frame $tb $i $DC_BEGIN_NAMED_STRUCT_DECL $DC_END_NAMED_STRUCT_DECL))
                                                    (set $stop (if (result i32) (i32.lt_u $t_end $end) (then (get $t_end)) (else (get $end))))
                                                    (when (call $tokens_raw_range_has_2577 $tb $i $stop) (return 1))
                                                    (set $i $t_end))
                                                  (else
                                                    (if (i32.eq $cp $DC_BEGIN_ENUM_DECL)
                                                      (then
                                                        (set $t_end (call $skip_balanced_frame $tb $i $DC_BEGIN_ENUM_DECL $DC_END_ENUM_DECL))
                                                        (set $stop (if (result i32) (i32.lt_u $t_end $end) (then (get $t_end)) (else (get $end))))
                                                        (when (call $tokens_raw_range_has_2577 $tb $i $stop) (return 1))
                                                        (set $i $t_end))
                                                      (else (set $i (i32.add $i 1))))))))))))))))))))))))))
        (br $lp)))
    (i32.const 0))

  (func $strip_routine_test_blocks (param $tb i32) (result i32)
    (local $n       i32)
    (local $base    i32)
    (local $p       i32)
    (local $cp      i32)
    (local $t_start i32)
    (local $t_end   i32)
    (local $out     i32)
    (set $n (call $tok_count $tb))
    (when (i32.eqz $n) (return $tb))
    (set $base 0)
    (when (i32.eq (call $tok_cp $tb 0) $DC_STAGE_L_INTERNAL_ITEM)
      (set $base (call $skip_all_comments $tb 1)))
    (when (i32.or (i32.ge_u $base $n) (i32.ne (call $tok_cp $tb $base) $DC_BEGIN_ROUTINE_DECL))
      (return $tb))
    (set $p (i32.add $base 2))
    (when (i32.eqz (call $read_tok_opt_atom $tb $p)) (return $tb))
    (set $p (call $skip_token_dc_type $tb $ret_i32_a))
    (when (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER))
      (return $tb))
    (when (i32.eqz (call $read_ident_bytes $tb $p)) (return $tb))
    (set $p $ret_i32_b)
    (block $pdone
      (loop $plp
        (set $p (call $skip_all_comments $tb $p))
        (br_if $pdone (i32.ge_u $p $n))
        (set $cp (call $tok_cp $tb $p))
        (if (i32.eq $cp $DC_PARAM_SLURPY)
          (then (set $p (call $skip_all_comments $tb (i32.add $p 1))))
          (else (br_if $pdone (i32.ne $cp $DC_ROUTINE_PARAM))))
        (br_if $pdone (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_ROUTINE_PARAM)))
        (set $p (call $skip_token_dc_type $tb (i32.add $p 1)))
        (when (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER))
          (return $tb))
        (when (i32.eqz (call $read_ident_bytes $tb $p)) (return $tb))
        (set $p $ret_i32_b)
        (br $plp)))
    (set $p (call $skip_all_comments $tb $p))
    (when (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_TEST_BLOCK))
      (return $tb))
    (set $t_start $p)
    (set $t_end $t_start)
    (block $tdone
      (loop $tlp
        (br_if $tdone (i32.or (i32.ge_u $t_end $n) (i32.ne (call $tok_cp $tb $t_end) $DC_BEGIN_TEST_BLOCK)))
        (set $t_end (call $skip_balanced_frame $tb $t_end $DC_BEGIN_TEST_BLOCK $DC_END_TEST_BLOCK))
        (set $t_end (call $skip_all_comments $tb $t_end))
        (br $tlp)))
    (set $out (call $tok_buf_new $n))
    (call $tok_extend_range $out $tb 0 $t_start)
    (call $tok_extend_range $out $tb $t_end $n)
    (get $out))

  (func $strip_all_routine_test_blocks (param $tb i32) (result i32)
    (local $n         i32)
    (local $out       i32)
    (local $copy_from i32)
    (local $i         i32)
    (local $changed   i32)
    (local $cp        i32)
    (local $end_r     i32)
    (local $r_slice   i32)
    (local $stripped  i32)
    (set $n (call $tok_count $tb))
    (set $out (call $tok_buf_new $n))
    (set $copy_from 0)
    (set $i 0)
    (set $changed 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then (set $i (call $skip_escaped_atom_at $tb $i $n)))
          (else
            (if (i32.eq $cp $DC_START_ENCAP_BINARY)
              (then
                (set $i (i32.add $i 1))
                (block $bdone
                  (loop $blp
                    (br_if $bdone (i32.ge_u $i $n))
                    (set $cp (call $tok_cp $tb $i))
                    (set $i (i32.add $i 1))
                    (br_if $bdone (i32.eq $cp $DC_END_ENCAP_BINARY))
                    (br $blp))))
              (else
                (if (call $is_comment_open_cp $cp)
                  (then (set $i (call $skip_all_comments $tb $i)))
                  (else
                    (if (i32.eq $cp $DC_BEGIN_LITERAL)
                      (then (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_LITERAL $DC_END_LITERAL)))
                      (else
                        (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                          (then (set $i (call $skip_balanced_frame $tb $i $DC_BEGIN_IDENTIFIER $DC_END_IDENTIFIER)))
                          (else
                            (if (i32.eq $cp $DC_BEGIN_ROUTINE_DECL)
                              (then
                                (set $end_r (call $skip_balanced_frame $tb $i $DC_BEGIN_ROUTINE_DECL $DC_END_ROUTINE_DECL))
                                (call $tok_extend_range $out $tb $copy_from $i)
                                (set $r_slice (call $tok_slice $tb $i $end_r))
                                (set $stripped (call $strip_routine_test_blocks $r_slice))
                                (when (i32.ne (call $tok_count $stripped) (call $tok_count $r_slice))
                                  (set $changed 1))
                                (call $tok_extend $out $stripped)
                                (set $copy_from $end_r)
                                (set $i $end_r))
                              (else (set $i (i32.add $i 1))))))))))))))
        (br $lp)))
    (when (i32.eqz $changed) (return $tb))
    (call $tok_extend_range $out $tb $copy_from $n)
    (get $out))

  (func $rehydrate_non_routine_decl_if_stripped (param $subj_lo i64) (param $subj_hi i64) (param $ident_b i32) (param $tb i32) (param $raw_tb i32) (result i32)
    (local $n          i32)
    (local $head       i32)
    (local $dc_pos     i32)
    (local $has_mid_ty i32)
    (local $has_dc     i32)
    (local $after_dc   i32)
    (local $name_pos   i32)
    (local $name_abs   i32)
    (local $fin_ident  i32)
    (local $out        i32)
    (set $n (call $tok_count $tb))
    (when (i32.lt_u $n 3) (return $raw_tb))
    (set $head (call $tok_cp $tb 0))
    (if (i32.or (i32.eq $head $DC_DECLARE_CONST) (i32.eq $head $DC_DECLARE_PUB))
      (then
        (set $dc_pos 1)
        (set $has_mid_ty 1))
      (else
        (if
          (i32.or
            (i32.eq $head $DC_BEGIN_POS_STRUCT_DECL)
            (i32.or (i32.eq $head $DC_BEGIN_NAMED_STRUCT_DECL) (i32.eq $head $DC_BEGIN_ENUM_DECL)))
          (then (set $dc_pos 2))
          (else
            (if (i32.eq $head $DC_DECLARE_BRAND_TYPE)
              (then
                (set $dc_pos 3)
                (set $has_mid_ty 1))
              (else (return $raw_tb)))))))
    (when (i32.ge_u $dc_pos $n) (return $raw_tb))
    (set $has_dc (i32.ne (call $tok_cp $tb $dc_pos) $DC_OPTIONAL_ABSENT))
    (when (i32.eqz (call $read_tok_opt_atom $tb $dc_pos)) (return $raw_tb))
    (set $after_dc $ret_i32_a)
    (set $name_pos
      (if (result i32) $has_mid_ty
        (then (call $skip_token_dc_type $tb $after_dc))
        (else (get $after_dc))))
    (when (i32.ge_u $name_pos $n) (return $raw_tb))
    (set $name_abs (i32.eq (call $tok_cp $tb $name_pos) $DC_OPTIONAL_ABSENT))
    (when (i32.and $has_dc (i32.eqz $name_abs)) (return $raw_tb))
    (set $fin_ident $ident_b)
    (when (i32.or (i32.eqz $fin_ident) (i32.eqz (call $is_valid_routine_ident $fin_ident)))
      (set $fin_ident (call $buf_new 24))
      (call $buf_push_u8 $fin_ident 95)
      (call $buf_push_u8 $fin_ident 95)
      (call $buf_push_u8 $fin_ident 100)
      (call $buf_push_u8 $fin_ident 99)
      (call $buf_push_u8 $fin_ident 95)
      (call $buf_push_dc_shorthand $fin_ident $subj_lo $subj_hi))
    (set $out (call $tok_buf_new (i32.add $n 16)))
    (call $tok_extend_range $out $tb 0 $dc_pos)
    (if $has_dc
      (then (call $tok_extend_range $out $tb $dc_pos $after_dc))
      (else (call $tok_push_atom $out $subj_lo $subj_hi)))
    (call $tok_extend_range $out $tb $after_dc $name_pos)
    (if $name_abs
      (then
        (call $tok_push_ident_buf $out $fin_ident)
        (call $tok_extend_range $out $tb (i32.add $name_pos 1) $n))
      (else (call $tok_extend_range $out $tb $name_pos $n)))
    (get $out))

  (func $wrap_routine_value_if_2240 (param $subj_lo i64) (param $subj_hi i64) (param $is_pub i32) (param $ident_b i32) (param $raw_tb i32) (result i32)
    (local $tb        i32)
    (local $n         i32)
    (local $ret_start i32)
    (local $ret_end   i32)
    (local $body_end  i32)
    (local $fin_ident i32)
    (local $out       i32)
    (set $tb (call $strip_leading_comments $raw_tb))
    (set $n (call $tok_count $tb))
    (when (i32.or (i32.lt_u $n 3) (i32.ne (call $tok_cp $tb 0) $DC_BEGIN_ROUTINE))
      (return (call $rehydrate_non_routine_decl_if_stripped $subj_lo $subj_hi $ident_b $tb $raw_tb)))
    (when (i32.ne (call $tok_cp $tb (i32.sub $n 1)) $DC_END_ROUTINE)
      (return $raw_tb))
    (set $ret_start (call $skip_all_comments $tb 1))
    (set $ret_end (call $skip_token_dc_type $tb $ret_start))
    (set $body_end (i32.sub $n 1))
    (when (i32.gt_u $ret_end $body_end) (return $raw_tb))
    (set $fin_ident $ident_b)
    (when (i32.or (i32.eqz $fin_ident) (i32.eqz (call $is_valid_routine_ident $fin_ident)))
      (set $fin_ident (call $buf_new 24))
      (call $buf_push_u8 $fin_ident 95) ;; '_'
      (call $buf_push_u8 $fin_ident 95) ;; '_'
      (call $buf_push_u8 $fin_ident 100) ;; 'd'
      (call $buf_push_u8 $fin_ident 99)  ;; 'c'
      (call $buf_push_u8 $fin_ident 95) ;; '_'
      (call $buf_push_dc_shorthand $fin_ident $subj_lo $subj_hi))
    (set $out (call $tok_buf_new (i32.add $n 16)))
    (call $tok_push_cp $out $DC_BEGIN_ROUTINE_DECL)
    (call $tok_push_cp
      $out
      (if (result i32) $is_pub (then (i32.const $DC_BOOLEAN_TRUE)) (else (i32.const $DC_BOOLEAN_FALSE))))
    (call $tok_push_atom $out $subj_lo $subj_hi)
    (call $tok_extend_range $out $tb $ret_start $ret_end)
    (call $tok_push_ident_buf $out $fin_ident)
    (call $tok_extend_range $out $tb $ret_end $body_end)
    (call $tok_push_cp $out $DC_END_ROUTINE_DECL)
    (get $out))

  (func $flip_decl_tokens_pub (param $tb i32) (result i32)
    (local $n    i32)
    (local $base i32)
    (local $h    i32)
    (local $out  i32)
    (set $n (call $tok_count $tb))
    (when (i32.eqz $n) (return $tb))
    (set $base 0)
    (when (i32.eq (call $tok_cp $tb 0) $DC_STAGE_L_INTERNAL_ITEM)
      (set $base (call $skip_all_comments $tb 1))
      (when (i32.ge_u $base $n) (return $tb)))
    (set $h (call $tok_cp $tb $base))
    (when (i32.eq $h $DC_DECLARE_CONST)
      (set $out (call $tok_buf_new $n))
      (call $tok_extend_range $out $tb 0 $base)
      (call $tok_push_cp $out $DC_DECLARE_PUB)
      (call $tok_extend_range $out $tb (i32.add $base 1) $n)
      (return $out))
    (when
      (i32.and
        (i32.gt_u $n (i32.add $base 1))
        (i32.and
          (i32.eq (call $tok_cp $tb (i32.add $base 1)) $DC_BOOLEAN_FALSE)
          (i32.or
            (i32.or (i32.eq $h $DC_BEGIN_ROUTINE_DECL) (i32.eq $h $DC_BEGIN_POS_STRUCT_DECL))
            (i32.or
              (i32.eq $h $DC_DECLARE_BRAND_TYPE)
              (i32.or (i32.eq $h $DC_BEGIN_NAMED_STRUCT_DECL) (i32.eq $h $DC_BEGIN_ENUM_DECL))))))
      (set $out (call $tok_buf_new $n))
      (call $tok_extend_range $out $tb 0 $base)
      (call $tok_push_cp $out $h)
      (call $tok_push_cp $out $DC_BOOLEAN_TRUE)
      (call $tok_extend_range $out $tb (i32.add $base 2) $n)
      (return $out))
    (get $tb))

  (func $extract_top_use_items (param $use_tb i32) (param $exclude_ns_b i32) (result i32)
    (local $seen      i32)
    (local $out       i32)
    (local $n         i32)
    (local $check_exc i32)
    (local $i         i32)
    (local $end_u     i32)
    (local $one_use   i32)
    (local $skip_self i32)
    (local $dup       i32)
    (local $si        i32)
    (local $sn        i32)
    (set $seen (call $buf_new 16))
    (set $n (call $tok_count $use_tb))
    (set $out (call $tok_buf_new $n))
    (set $check_exc (i32.gt_u (i32.load offset=4 $exclude_ns_b) 0))
    (set $i 0)
    (block $done
      (loop $lp
        (set $i (call $skip_all_comments $use_tb $i))
        (br_if $done (i32.or (i32.ge_u $i $n) (i32.ne (call $tok_cp $use_tb $i) $DC_BEGIN_USE_IMPORT)))
        (set $end_u (call $skip_balanced_frame $use_tb $i $DC_BEGIN_USE_IMPORT $DC_END_USE_IMPORT))
        (set $one_use (call $tok_slice $use_tb $i $end_u))
        (set $skip_self 0)
        (when $check_exc
          (when (call $read_filepath_segs $one_use 1)
            (when (call $buf_eq (call $join_ns_segs $ret_i32_a) $exclude_ns_b)
              (set $skip_self 1))))
        (when (i32.eqz $skip_self)
          (set $dup 0)
          (set $sn (call $buf_count_i32 $seen))
          (set $si 0)
          (block $sdone
            (loop $slp
              (br_if $sdone (i32.ge_u $si $sn))
              (when (call $tok_list_eq (call $buf_get_i32 $seen $si) $one_use)
                (set $dup 1)
                (br $sdone))
              (set $si (i32.add $si 1))
              (br $slp)))
          (when (i32.eqz $dup)
            (call $buf_push_i32 $seen $one_use)
            (call $tok_extend $out $one_use)))
        (set $i $end_u)
        (br $lp)))
    (get $out))

  (func $build_synthetic_stage1_module (param $has_ns i32) (param $ns_segs_b i32) (param $use_tb i32) (param $body_tb i32) (result i32)
    (local $out i32)
    (set $out (call $tok_buf_new (i32.add (call $tok_count $use_tb) (i32.add (call $tok_count $body_tb) 32))))
    (call $tok_push_cp $out $DC_BEGIN_MODULE)
    (if $has_ns
      (then
        (call $tok_push_cp $out $DC_NAMESPACE_DECL)
        (call $tok_extend $out (call $encode_filepath_variant $ns_segs_b 0 0 0)))
      (else
        (call $tok_push_cp $out $DC_OPTIONAL_ABSENT)))
    (call $tok_extend $out $use_tb)
    (call $tok_extend $out $body_tb)
    (call $tok_push_cp $out $DC_END_MODULE)
    (get $out))

  ;; Rewrites top-level `Dc 2194` and `Dc 2195` module-path headers in `$tb` to `$hdr_mode` (`no-op` when `$hdr_mode == 0`).
  (func $normalize_module_stream_hdr_mode (param $tb i32) (param $hdr_mode i32) (result i32)
    (local $n        i32)
    (local $out      i32)
    (local $pos      i32)
    (local $open_pos i32)
    (local $open_cp  i32)
    (local $close_cp i32)
    (local $mod_end  i32)
    (local $p        i32)
    (local $ns_pos   i32)
    (local $u_pos    i32)
    (local $u_segs   i32)
    (local $u_after  i32)
    (local $end_u    i32)
    (when (i32.eqz $hdr_mode) (return $tb))
    (set $n (call $tok_count $tb))
    (set $out (call $tok_buf_new (i32.add $n 64)))
    (set $pos 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $pos $n))
        (set $open_pos (call $skip_all_comments $tb $pos))
        (call $tok_extend_range $out $tb $pos $open_pos)
        (br_if $done (i32.ge_u $open_pos $n))
        (set $open_cp (call $tok_cp $tb $open_pos))
        (if (i32.eq $open_cp $DC_BEGIN_STAGER_MODULE)
          (then (set $close_cp $DC_END_STAGER_MODULE))
          (else
            (when (i32.ne $open_cp $DC_BEGIN_MODULE) (return $tb))
            (set $close_cp $DC_END_MODULE)))
        (set $mod_end (call $skip_balanced_frame $tb $open_pos $open_cp $close_cp))
        (call $tok_push_cp $out $open_cp)
        (set $p (i32.add $open_pos 1))
        (set $ns_pos (call $skip_all_comments $tb $p))
        (call $tok_extend_range $out $tb $p $ns_pos)
        (set $p $ns_pos)
        (when (i32.lt_u $p $mod_end)
          (if (i32.eq (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT)
            (then
              (call $tok_push_cp $out $DC_OPTIONAL_ABSENT)
              (set $p (i32.add $p 1)))
            (else
              (when (i32.eq (call $tok_cp $tb $p) $DC_NAMESPACE_DECL)
                (when (i32.eqz (call $read_filepath_segs $tb (i32.add $p 1)))
                  (return $tb))
                (call $tok_push_cp $out $DC_NAMESPACE_DECL)
                (call $tok_extend $out (call $encode_filepath_variant $ret_i32_a 0 0 $hdr_mode))
                (set $p $ret_i32_b)))))
        (block $udone
          (loop $ulp
            (br_if $udone (i32.ge_u $p $mod_end))
            (set $u_pos (call $skip_all_comments $tb $p))
            (br_if $udone (i32.or (i32.ge_u $u_pos $mod_end) (i32.ne (call $tok_cp $tb $u_pos) $DC_BEGIN_USE_IMPORT)))
            (call $tok_extend_range $out $tb $p $u_pos)
            (when (i32.eqz (call $read_filepath_segs $tb (i32.add $u_pos 1)))
              (return $tb))
            (set $u_segs $ret_i32_a)
            (set $u_after $ret_i32_b)
            (set $end_u (call $skip_balanced_frame $tb $u_pos $DC_BEGIN_USE_IMPORT $DC_END_USE_IMPORT))
            (call $tok_push_cp $out $DC_BEGIN_USE_IMPORT)
            (call $tok_extend $out (call $encode_filepath_variant $u_segs 0 0 $hdr_mode))
            (call $tok_extend_range $out $tb $u_after $end_u)
            (set $p $end_u)
            (br $ulp)))
        (call $tok_extend_range $out $tb $p $mod_end)
        (set $pos $mod_end)
        (br $lp)))
    (get $out))

  ;; Builds the canonical StageL 3 `step` adapter (`v/l/u8/step l/u8/input :: dc/<sh> /input.`).
  (func $build_stagel_converter_entry_module (param $conv_lo i64) (param $conv_hi i64) (result i32)
    (local $out   i32)
    (local $b_stp i32)
    (local $b_inp i32)
    (set $b_stp (call $buf_new 8))
    (call $buf_push_u8 $b_stp 115) ;; 's'
    (call $buf_push_u8 $b_stp 116) ;; 't'
    (call $buf_push_u8 $b_stp 101) ;; 'e'
    (call $buf_push_u8 $b_stp 112) ;; 'p'
    (set $b_inp (call $buf_new 8))
    (call $buf_push_u8 $b_inp 105) ;; 'i'
    (call $buf_push_u8 $b_inp 110) ;; 'n'
    (call $buf_push_u8 $b_inp 112) ;; 'p'
    (call $buf_push_u8 $b_inp 117) ;; 'u'
    (call $buf_push_u8 $b_inp 116) ;; 't'
    (set $out (call $tok_buf_new 32))
    (call $tok_push_cp $out $DC_BEGIN_MODULE)
    (call $tok_push_cp $out $DC_OPTIONAL_ABSENT)
    (call $tok_push_cp $out $DC_BEGIN_ROUTINE_DECL)
    (call $tok_push_cp $out $DC_BOOLEAN_FALSE)
    (call $tok_push_cp $out $DC_OPTIONAL_ABSENT)
    (call $tok_push_cp $out $DC_STAGEL_LIST_TYPE)
    (call $tok_push_cp $out $FMT_U8)
    (call $tok_push_ident_buf $out $b_stp)
    (call $tok_push_cp $out $DC_ROUTINE_PARAM)
    (call $tok_push_cp $out $DC_STAGEL_LIST_TYPE)
    (call $tok_push_cp $out $FMT_U8)
    (call $tok_push_ident_buf $out $b_inp)
    (call $tok_push_cp $out $DC_BEGIN_ROUTINE_CALL)
    (call $tok_push_atom $out $conv_lo $conv_hi)
    (call $tok_push_cp $out $DC_TYPED_VALUE_REF)
    (call $tok_push_cp $out $DC_OPTIONAL_ABSENT)
    (call $tok_push_ident_buf $out $b_inp)
    (call $tok_push_cp $out $DC_END_ROUTINE_CALL)
    (call $tok_push_cp $out $DC_END_ROUTINE_DECL)
    (call $tok_push_cp $out $DC_END_MODULE)
    (get $out))

  ;; ---------------------------------------------------------------------------
  ;; 4. Raw `Dc 1961` Graph Client, Active Folding, & Interned Node Expansion
  ;; ---------------------------------------------------------------------------

  (func $init_raw_caches
    (global.set $raw_cache_buckets (call $alloc 4096))
    (global.set $act_memo_buckets (call $alloc 4096))
    (global.set $node_verb_buckets (call $alloc 4096))
    (global.set $rev_tables_loaded 0)
    (global.set $sup_target_buckets (call $alloc 4096))
    (global.set $ret_target_buckets (call $alloc 4096))
    (global.set $sl_int_loaded 0)
    (global.set $sl_int_set 0))

  (func $get_or_init_bucket1024 (param $table i32) (param $b_idx i32) (result i32)
    (local $slot i32)
    (local $b    i32)
    (set $slot (i32.add $table (i32.shl (i32.and $b_idx 1023) 2)))
    (set $b (i32.load $slot))
    (when (i32.eqz $b)
      (set $b (call $buf_new 16))
      (i32.store $slot $b))
    (get $b))

  (func $lookup_node_verb_cache (param $node_id i64) (result i32)
    (local $slot   i32)
    (local $bucket i32)
    (local $n      i32)
    (local $i      i32)
    (local $ent    i32)
    (set $slot (i32.add $node_verb_buckets (i32.shl (i32.and (i32.wrap_i64 $node_id) 1023) 2)))
    (set $bucket (i32.load $slot))
    (when (i32.eqz $bucket) (return 0))
    (set $n (call $buf_count_i32 $bucket))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $ent (call $buf_get_i32 $bucket $i))
        (when (i64.eq (i64.load $ent) $node_id)
          (global.set $ret_i32_a (i32.load offset=12 $ent))
          (return (i32.load offset=8 $ent)))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 0))

  (func $put_node_verb_cache (param $node_id i64) (param $state i32) (param $tb i32)
    (local $bucket i32)
    (local $n      i32)
    (local $i      i32)
    (local $ent    i32)
    (set $bucket (call $get_or_init_bucket1024 $node_verb_buckets (i32.wrap_i64 $node_id)))
    (set $n (call $buf_count_i32 $bucket))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $ent (call $buf_get_i32 $bucket $i))
        (when (i64.eq (i64.load $ent) $node_id) (return))
        (set $i (i32.add $i 1))
        (br $lp)))
    (set $ent (call $alloc 16))
    (i64.store $ent $node_id)
    (i32.store offset=8 $ent $state)
    (i32.store offset=12 $ent $tb)
    (call $buf_push_i32 $bucket $ent))

  (func $hash_tok_buf (param $tb i32) (result i32)
    (local $n  i32)
    (local $i  i32)
    (local $h  i64)
    (set $n (call $tok_count $tb))
    (set $h (i64.const -3750763034362895579)) ;; FNV-1a 64-bit offset basis
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $h (i64.mul (i64.xor $h (call $tok_lo $tb $i)) (i64.const 1099511628211)))
        (set $h (i64.mul (i64.xor $h (call $tok_hi $tb $i)) (i64.const 1099511628211)))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.wrap_i64 (i64.xor $h (i64.shr_u $h (i64.const 32)))))

  ;; Executes raw capability request `$req_tb` (prefixing `Dc 1938 Dc 641 $pin_id` if pinned).
  ;; Returns `$resp_tb`, or `0` on error (populating `$err_toks`).
  (func $raw_call_cached (param $req_tb i32) (result i32)
    (local $eff_tb   i32)
    (local $h        i32)
    (local $b_idx    i32)
    (local $bucket   i32)
    (local $bn       i32)
    (local $bi       i32)
    (local $entry    i32)
    (local $req_b    i32)
    (local $resp_ptr i32)
    (local $resp_len i32)
    (local $resp_tb  i32)

    (if (global.get $has_pin)
      (then
        (set $eff_tb (call $tok_buf_new (i32.add (call $tok_count $req_tb) 6)))
        (call $tok_push_cp $eff_tb $DC_RESOLVE_TO_PIN)
        (call $tok_push_cp $eff_tb $DC_BEGIN_PIN_DESCRIPTION)
        (call $tok_push_cp $eff_tb $DC_SYSTEM_MOST_RECENT_NODE_ID)
        (call $tok_push_raw_atom $eff_tb (global.get $pin_id) (i64.const 0) 0)
        (call $tok_push_cp $eff_tb $DC_END_PIN_DESCRIPTION)
        (call $tok_extend $eff_tb $req_tb))
      (else
        (set $eff_tb $req_tb)))

    (set $h (call $hash_tok_buf $eff_tb))
    (set $b_idx (i32.and $h 1023))
    (set $bucket (call $get_or_init_bucket1024 $raw_cache_buckets $b_idx))
    (set $bn (call $buf_count_i32 $bucket))
    (set $bi 0)
    (block $cdone
      (loop $clp
        (br_if $cdone (i32.ge_u $bi $bn))
        (set $entry (call $buf_get_i32 $bucket $bi))
        (when
          (i32.and
            (i32.eq (i32.load $entry) $h)
            (call $tok_list_eq (i32.load offset=4 $entry) $eff_tb))
          (return (i32.load offset=8 $entry)))
        (set $bi (i32.add $bi 1))
        (br $clp)))

    (set $req_b (call $encode_dctf_stream $eff_tb))
    (i32.store $MB_OUT_PTR (i32.load $req_b))
    (i32.store $MB_OUT_LEN (i32.load offset=4 $req_b))
    (call $__ctb_capability_yield)
    (set $resp_ptr (i32.load $MB_IN_PTR))
    (set $resp_len (i32.load $MB_IN_LEN))
    (set $resp_tb (call $decode_dctf_stream $resp_ptr $resp_len))
    (when (i32.eqz $resp_tb)
      ;; "Bad raw DcTF"
      (call $set_err_short 12 (i64.const 0x4420776172206461) (i64.const 0x46546344))
      (return 0))
    (when
      (i32.and
        (i32.eq (call $tok_count $resp_tb) 1)
        (i32.or
          (i32.eq (call $tok_cp $resp_tb 0) $DC_CAPABILITY_DENY)
          (i32.eq (call $tok_cp $resp_tb 0) $DC_SEMANTIC_DECOMP)))
      ;; "Raw cap denied"
      (call $set_err_short 14 (i64.const 0x2070616320776152) (i64.const 0x6465696e6564))
      (return 0))
    (when (call $is_error_record $resp_tb)
      (when (i32.eqz (global.get $err_toks))
        (global.set $err_toks $resp_tb))
      (return 0))

    (set $entry (call $alloc 16))
    (i32.store $entry $h)
    (i32.store offset=4 $entry $eff_tb)
    (i32.store offset=8 $entry $resp_tb)
    (call $buf_push_i32 $bucket $entry)
    (get $resp_tb))

  ;; Queries raw System-block watermark (`> 0` present, `0` empty graph, `-1` error).
  (func $raw_query_watermark (result i64)
    (local $req  i32)
    (local $resp i32)
    (set $req (call $tok_buf_new 4))
    (call $tok_push_cp $req $DC_RAW_SYSTEM_GRAPH_QUERY)
    (call $tok_push_cp $req $DC_SYSTEM_MOST_RECENT_NODE_ID)
    (call $tok_push_cp $req $DC_WILDCARD_PATTERN)
    (set $resp (call $raw_call_cached $req))
    (when (i32.eqz $resp) (return (i64.const -1)))
    (when
      (i32.and
        (i32.eq (call $tok_count $resp) 1)
        (i32.eq (call $tok_cp $resp 0) $DC_OPTIONAL_ABSENT))
      (return (i64.const 0)))
    (when
      (i32.or
        (i32.ne (call $tok_count $resp) 2)
        (i32.ne (call $tok_cp $resp 0) $DC_SYSTEM_MOST_RECENT_NODE_ID))
      ;; "Bad watermark"
      (call $set_err_short 13 (i64.const 0x6574617720646142) (i64.const 0x6b72616d72))
      (return (i64.const -1)))
    (call $tok_lo $resp 1))

  ;; Queries verbatim raw tokens of `$node_id` -> `0` absent, `1` present (`$ret_i32_a = tb`), `2` err.
  (func $raw_query_node_verbatim (param $node_id i64) (result i32)
    (local $cached i32)
    (local $req    i32)
    (local $resp   i32)
    (set $cached (call $lookup_node_verb_cache $node_id))
    (when (i32.eq $cached 1) (return 1))
    (when (i32.eq $cached 2) (return 0))
    (set $req (call $tok_buf_new 8))
    (call $tok_push_cp $req $DC_RAW_SYSTEM_GRAPH_QUERY)
    (call $tok_push_cp $req $DC_BEGIN_GRAPH_NODE_DEF)
    (call $tok_push_raw_atom $req $node_id (i64.const 0) 0)
    (call $tok_push_cp $req $DC_WILDCARD_PATTERN)
    (call $tok_push_cp $req $DC_END_GRAPH_NODE_DEF)
    (set $resp (call $raw_call_cached $req))
    (when (i32.eqz $resp) (return 2))
    (when
      (i32.and
        (i32.eq (call $tok_count $resp) 1)
        (i32.eq (call $tok_cp $resp 0) $DC_OPTIONAL_ABSENT))
      (call $put_node_verb_cache $node_id 2 0)
      (return 0))
    (when (i32.eqz (call $read_escaped_literal $resp 0))
      ;; "Bad node lit"
      (call $set_err_short 12 (i64.const 0x65646f6e20646142) (i64.const 0x74696c20))
      (return 2))
    (when
      (i32.or
        (i32.ne $ret_i32_a $DC_TYPE_STRING)
        (i32.ne $ret_i32_c (call $tok_count $resp)))
      (call $set_err_short 12 (i64.const 0x65646f6e20646142) (i64.const 0x74696c20))
      (return 2))
    (call $put_node_verb_cache $node_id 1 $ret_i32_b)
    (global.set $ret_i32_a $ret_i32_b)
    (i32.const 1))

  ;; Queries raw node IDs matching `$target_tb` verbatim -> `$tok_buf` of IDs (`0` on error).
  (func $raw_query_exact_tokens (param $target_tb i32) (result i32)
    (local $req  i32)
    (local $resp i32)
    (local $n    i32)
    (local $end  i32)
    (local $i    i32)
    (local $ids  i32)
    (when (i32.eqz (call $tok_count $target_tb))
      (return (call $tok_buf_new 4)))
    (set $req (call $tok_buf_new (i32.add (call $tok_count $target_tb) 4)))
    (call $tok_push_cp $req $DC_RAW_SYSTEM_GRAPH_QUERY)
    (call $tok_push_cp $req $DC_BEGIN_GRAPH_NODE_DEF)
    (call $tok_push_cp $req $DC_WILDCARD_PATTERN)
    (call $tok_extend $req $target_tb)
    (call $tok_push_cp $req $DC_END_GRAPH_NODE_DEF)
    (set $resp (call $raw_call_cached $req))
    (when (i32.eqz $resp) (return 0))
    (set $n (call $tok_count $resp))
    (when
      (i32.or
        (i32.lt_u $n 2)
        (i32.or
          (i32.ne (call $tok_cp $resp 0) $DC_BEGIN_LIST)
          (i32.ne (call $tok_cp $resp (i32.sub $n 1)) $DC_END_LIST)))
      ;; "Bad exact list"
      (call $set_err_short 14 (i64.const 0x61786520646142) (i64.const 0x7473696c207463))
      (return 0))
    (set $ids (call $tok_buf_new 4))
    (set $i 1)
    (set $end (i32.sub $n 1))
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $end))
        (when (i32.eqz (call $consume_raw_atom $resp $i))
          (call $set_err_short 14 (i64.const 0x61786520646142) (i64.const 0x7473696c207463))
          (return 0))
        (call $tok_push $ids $ret_i64_lo $ret_i64_hi)
        (set $i $ret_i32_a)
        (when (i32.lt_u $i $end)
          (when (i32.ne (call $tok_cp $resp $i) $DC_LIST_SEP)
            (call $set_err_short 14 (i64.const 0x61786520646142) (i64.const 0x7473696c207463))
            (return 0))
          (set $i (i32.add $i 1)))
        (br $lp)))
    (get $ids))

  ;; Queries all cursor-paginated raw posting pages (`1024` per page) matching `$req_toks_tb`.
  ;; Returns `$buf` of `RawNodeRec*` (`16` bytes: `+0 node_id: i64, +8 toks_tb: i32`), or `0` on error.
  (func $raw_query_all_postings (param $req_toks_tb i32) (result i32)
    (local $all        i32)
    (local $has_after  i32)
    (local $after_id   i64)
    (local $req        i32)
    (local $rn         i32)
    (local $ri         i32)
    (local $resp       i32)
    (local $n          i32)
    (local $end        i32)
    (local $i          i32)
    (local $page_cnt   i32)
    (local $nid        i64)
    (local $rec        i32)
    (set $all (call $buf_new 32))
    (set $has_after 0)
    (set $after_id (i64.const 0))
    (set $rn (call $tok_count $req_toks_tb))
    (block $pdone
      (loop $plp
        (set $req (call $tok_buf_new (i32.add (i32.shl $rn 1) 12)))
        (call $tok_push_cp $req $DC_RAW_SYSTEM_GRAPH_QUERY)
        (if $has_after
          (then (call $tok_push_raw_atom $req $after_id (i64.const 0) 0))
          (else (call $tok_push_cp $req $DC_OPTIONAL_ABSENT)))
        ;; `[number: 1024]` = `Dc 6 f199 Dc 143 Dc 127 Dc 7`
        (call $tok_push_cp $req $DC_BEGIN_NUMBER)
        (call $tok_push_cp $req $FMT_INTEGER)
        (call $tok_push_cp $req $DC_BASE64_16)
        (call $tok_push_cp $req $DC_BASE64_START)
        (call $tok_push_cp $req $DC_END_NUMBER)
        (call $tok_push_cp $req $DC_BEGIN_LIST)
        (call $tok_push_cp $req $DC_TYPE_ATOM_DC)
        (set $ri 0)
        (block $rdone
          (loop $rlp
            (br_if $rdone (i32.ge_u $ri $rn))
            (when (i32.gt_u $ri 0) (call $tok_push_cp $req $DC_LIST_SEP))
            (call $tok_push_raw_atom
              $req
              (call $tok_lo $req_toks_tb $ri)
              (call $tok_hi $req_toks_tb $ri)
              1)
            (set $ri (i32.add $ri 1))
            (br $rlp)))
        (call $tok_push_cp $req $DC_END_LIST)
        (set $resp (call $raw_call_cached $req))
        (when (i32.eqz $resp) (return 0))
        (set $n (call $tok_count $resp))
        (when
          (i32.or
            (i32.lt_u $n 2)
            (i32.or
              (i32.ne (call $tok_cp $resp 0) $DC_BEGIN_LIST)
              (i32.ne (call $tok_cp $resp (i32.sub $n 1)) $DC_END_LIST)))
          ;; "Bad postings"
          (call $set_err_short 12 (i64.const 0x74736f7020646142) (i64.const 0x73676e69))
          (return 0))
        (set $i 1)
        (set $end (i32.sub $n 1))
        (set $page_cnt 0)
        (block $idone
          (loop $ilp
            (br_if $idone (i32.ge_u $i $end))
            (when (i32.ne (call $tok_cp $resp $i) $DC_BEGIN_GRAPH_NODE_DEF)
              (call $set_err_short 12 (i64.const 0x74736f7020646142) (i64.const 0x73676e69))
              (return 0))
            (set $i (i32.add $i 1))
            (when (i32.eqz (call $consume_raw_atom $resp $i))
              (call $set_err_short 12 (i64.const 0x74736f7020646142) (i64.const 0x73676e69))
              (return 0))
            (set $nid $ret_i64_lo)
            (set $i $ret_i32_a)
            (when (i32.eqz (call $read_escaped_literal $resp $i))
              (call $set_err_short 12 (i64.const 0x74736f7020646142) (i64.const 0x73676e69))
              (return 0))
            (when (i32.ne $ret_i32_a $DC_TYPE_STRING)
              (call $set_err_short 12 (i64.const 0x74736f7020646142) (i64.const 0x73676e69))
              (return 0))
            (set $i $ret_i32_c)
            (when (i32.or (i32.ge_u $i $end) (i32.ne (call $tok_cp $resp $i) $DC_END_GRAPH_NODE_DEF))
              (call $set_err_short 12 (i64.const 0x74736f7020646142) (i64.const 0x73676e69))
              (return 0))
            (set $i (i32.add $i 1))
            (set $rec (call $alloc 16))
            (i64.store $rec $nid)
            (i32.store offset=8 $rec $ret_i32_b)
            (call $put_node_verb_cache $nid 1 $ret_i32_b)
            (call $buf_push_i32 $all $rec)
            (set $has_after 1)
            (set $after_id $nid)
            (set $page_cnt (i32.add $page_cnt 1))
            (when (i32.lt_u $i $end)
              (when (i32.ne (call $tok_cp $resp $i) $DC_LIST_SEP)
                (call $set_err_short 12 (i64.const 0x74736f7020646142) (i64.const 0x73676e69))
                (return 0))
              (set $i (i32.add $i 1)))
            (br $ilp)))
        (br_if $pdone (i32.lt_u $page_cnt 1024))
        (br $plp)))
    (get $all))

  ;; Parses `$tb` as a 3-atom `<unescaped_verb> <subj> <obj>` statement.
  ;; Returns `1` on success, writing `40`-byte `DirectStmt` into `$dst`
  ;; (`+0 verb_cp: i32, +8 subj_lo: i64, +16 subj_hi: i64, +24 obj_lo: i64, +32 obj_hi: i64`).
  (func $parse_direct_stmt (param $tb i32) (param $dst i32) (result i32)
    (local $v_cp i32)
    (local $pos  i32)
    (when (i32.eqz (call $consume_raw_atom $tb 0)) (return 0))
    (when (i32.or $ret_i32_b (i32.or (i64.ne $ret_i64_hi (i64.const 0)) (i64.gt_u $ret_i64_lo (i64.const 67108863))))
      (return 0))
    (set $v_cp (i32.wrap_i64 $ret_i64_lo))
    (set $pos $ret_i32_a)
    (when (i32.eqz (call $consume_raw_atom $tb $pos)) (return 0))
    (i64.store offset=8 $dst $ret_i64_lo)
    (i64.store offset=16 $dst $ret_i64_hi)
    (set $pos $ret_i32_a)
    (when (i32.eqz (call $consume_raw_atom $tb $pos)) (return 0))
    (when (i32.ne $ret_i32_a (call $tok_count $tb)) (return 0))
    (i32.store $dst $v_cp)
    (i64.store offset=24 $dst $ret_i64_lo)
    (i64.store offset=32 $dst $ret_i64_hi)
    (i32.const 1))

  (func $tokens_are_has_a_stmt (param $tb i32) (result i32)
    (local $st i32)
    (set $st (call $alloc 40))
    (when (call $parse_direct_stmt $tb $st)
      (return (i32.eq (i32.load $st) $DC_HAS_A)))
    (when (i32.and (i32.ge_u (call $tok_count $tb) 5) (i32.eq (call $tok_cp $tb 0) $DC_DISTRIBUTE_OVER_EACH))
      (when (call $consume_raw_atom $tb 1)
        (when (i32.and (i32.eqz $ret_i32_b) (i64.eqz $ret_i64_hi))
          (return (i64.eq $ret_i64_lo (i64.const 1114696))))))
    (i32.const 0))

  (func $lookup_active_memo (param $node_id i64) (result i32)
    (local $slot   i32)
    (local $bucket i32)
    (local $n      i32)
    (local $i      i32)
    (local $ent    i32)
    (set $slot (i32.add $act_memo_buckets (i32.shl (i32.and (i32.wrap_i64 $node_id) 1023) 2)))
    (set $bucket (i32.load $slot))
    (when (i32.eqz $bucket) (return 0))
    (set $n (call $buf_count_i32 $bucket))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $ent (call $buf_get_i32 $bucket $i))
        (when (i64.eq (i64.load $ent) $node_id)
          (return (i32.load offset=8 $ent)))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 0))

  (func $put_active_memo (param $node_id i64) (param $state i32)
    (local $bucket i32)
    (local $n      i32)
    (local $i      i32)
    (local $ent    i32)
    (set $bucket (call $get_or_init_bucket1024 $act_memo_buckets (i32.wrap_i64 $node_id)))
    (set $n (call $buf_count_i32 $bucket))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $ent (call $buf_get_i32 $bucket $i))
        (when (i64.eq (i64.load $ent) $node_id)
          (i32.store offset=8 $ent $state)
          (return))
        (set $i (i32.add $i 1))
        (br $lp)))
    (set $ent (call $alloc 16))
    (i64.store $ent $node_id)
    (i32.store offset=8 $ent $state)
    (call $buf_push_i32 $bucket $ent))

  ;; Preloads all `Dc 591` (`Supersedes`) and `Dc 592` (`Retracts`) postings once per session
  ;; into `$sup_target_buckets` / `$ret_target_buckets` indexed by target `obj_id` (`1`=ok, `0`=err).
  (func $ensure_rev_tables_loaded (result i32)
    (local $req_tb i32)
    (local $posts  i32)
    (local $pn     i32)
    (local $pi     i32)
    (local $rec    i32)
    (local $sid    i64)
    (local $tid    i64)
    (local $st     i32)
    (local $pair   i32)
    (local $bucket i32)
    (when (global.get $rev_tables_loaded) (return 1))
    (set $st (call $alloc 40))

    ;; 1. All `[Dc 591]` postings
    (set $req_tb (call $tok_buf_new 2))
    (call $tok_push_cp $req_tb $DC_SUPERSEDES)
    (set $posts (call $raw_query_all_postings $req_tb))
    (when (i32.eqz $posts) (return 0))
    (set $pn (call $buf_count_i32 $posts))
    (set $pi 0)
    (block $sdone
      (loop $slp
        (br_if $sdone (i32.ge_u $pi $pn))
        (set $rec (call $buf_get_i32 $posts $pi))
        (set $sid (i64.load $rec))
        (when (call $parse_direct_stmt (i32.load offset=8 $rec) $st)
          (when (i32.and (i32.eq (i32.load $st) $DC_SUPERSEDES) (i64.eqz (i64.load offset=32 $st)))
            (set $tid (i64.load offset=24 $st))
            (when (i64.ne $sid $tid)
              (set $bucket (call $get_or_init_bucket1024 $sup_target_buckets (i32.wrap_i64 $tid)))
              (set $pair (call $alloc 16))
              (i64.store $pair $tid)
              (i64.store offset=8 $pair $sid)
              (call $buf_push_i32 $bucket $pair))))
        (set $pi (i32.add $pi 1))
        (br $slp)))

    ;; 2. All `[Dc 592]` postings
    (set $req_tb (call $tok_buf_new 2))
    (call $tok_push_cp $req_tb $DC_RETRACTS)
    (set $posts (call $raw_query_all_postings $req_tb))
    (when (i32.eqz $posts) (return 0))
    (set $pn (call $buf_count_i32 $posts))
    (set $pi 0)
    (block $rdone
      (loop $rlp
        (br_if $rdone (i32.ge_u $pi $pn))
        (set $rec (call $buf_get_i32 $posts $pi))
        (set $sid (i64.load $rec))
        (when (call $parse_direct_stmt (i32.load offset=8 $rec) $st)
          (when
            (i32.and
              (i32.eq (i32.load $st) $DC_RETRACTS)
              (i32.and
                (i32.and (i64.eqz (i64.load offset=16 $st)) (i64.eq (i64.load offset=8 $st) (i64.const 1114727)))
                (i64.eqz (i64.load offset=32 $st))))
            (set $tid (i64.load offset=24 $st))
            (when (i64.ne $sid $tid)
              (set $bucket (call $get_or_init_bucket1024 $ret_target_buckets (i32.wrap_i64 $tid)))
              (set $pair (call $alloc 16))
              (i64.store $pair $tid)
              (i64.store offset=8 $pair $sid)
              (call $buf_push_i32 $bucket $pair))))
        (set $pi (i32.add $pi 1))
        (br $rlp)))

    (global.set $rev_tables_loaded 1)
    (i32.const 1))

  ;; Evaluates active status of `$node_id` (`1` = active, `0` = inactive, `-1` = error).
  (func $is_node_active (param $node_id i64) (result i32)
    (local $memo      i32)
    (local $tag       i32)
    (local $node_tb   i32)
    (local $bucket    i32)
    (local $pn        i32)
    (local $pi        i32)
    (local $pair      i32)
    (local $sid       i64)
    (local $st        i32)
    (local $sub_act   i32)
    (local $sv        i32)
    (local $ss_lo     i64)
    (local $ss_hi     i64)
    (local $so_lo     i64)
    (local $so_hi     i64)

    (set $memo (call $lookup_active_memo $node_id))
    (when (i32.or (i32.eq $memo 1) (i32.eq $memo 3)) (return 1))
    (when (i32.eq $memo 2) (return 0))
    (when (i32.eqz (call $ensure_rev_tables_loaded)) (return -1))

    (call $put_active_memo $node_id 3)
    (set $tag (call $raw_query_node_verbatim $node_id))
    (when (i32.eq $tag 2) (return -1))
    (when (i32.eqz $tag)
      (call $put_active_memo $node_id 2)
      (return 0))
    (set $node_tb $ret_i32_a)
    (set $st (call $alloc 40))

    ;; 1. Incoming `Dc 591` (`Supersedes`) postings from preloaded table
    (set $bucket (i32.load (i32.add $sup_target_buckets (i32.shl (i32.and (i32.wrap_i64 $node_id) 1023) 2))))
    (when $bucket
      (set $pn (call $buf_count_i32 $bucket))
      (set $pi 0)
      (block $sdone
        (loop $slp
          (br_if $sdone (i32.ge_u $pi $pn))
          (set $pair (call $buf_get_i32 $bucket $pi))
          (when (i64.eq (i64.load $pair) $node_id)
            (set $sid (i64.load offset=8 $pair))
            (set $sub_act (call $is_node_active $sid))
            (when (i32.lt_s $sub_act 0) (return -1))
            (when $sub_act
              (call $put_active_memo $node_id 2)
              (return 0)))
          (set $pi (i32.add $pi 1))
          (br $slp))))

    ;; 2. Incoming `Dc 592` (`Retracts`) postings from preloaded table
    (set $bucket (i32.load (i32.add $ret_target_buckets (i32.shl (i32.and (i32.wrap_i64 $node_id) 1023) 2))))
    (when $bucket
      (set $pn (call $buf_count_i32 $bucket))
      (set $pi 0)
      (block $rdone
        (loop $rlp
          (br_if $rdone (i32.ge_u $pi $pn))
          (set $pair (call $buf_get_i32 $bucket $pi))
          (when (i64.eq (i64.load $pair) $node_id)
            (set $sid (i64.load offset=8 $pair))
            (set $sub_act (call $is_node_active $sid))
            (when (i32.lt_s $sub_act 0) (return -1))
            (when $sub_act
              (call $put_active_memo $node_id 2)
              (return 0)))
          (set $pi (i32.add $pi 1))
          (br $rlp))))

    ;; 3. Cascading `Dc 610` (`Has value`) and `Dc 584 ... Dc 570` (`Preferred`) inactivation
    (when (call $parse_direct_stmt $node_tb $st)
      (set $sv (i32.load $st))
      (set $ss_lo (i64.load offset=8 $st))
      (set $ss_hi (i64.load offset=16 $st))
      (set $so_lo (i64.load offset=24 $st))
      (set $so_hi (i64.load offset=32 $st))
      (if (i32.and (i32.eq $sv $DC_HAS_VALUE) (call $u128_is_sys_id $ss_lo $ss_hi))
        (then
          (set $sub_act (call $is_node_active $ss_lo))
          (when (i32.lt_s $sub_act 0) (return -1))
          (when (i32.eqz $sub_act)
            (call $put_active_memo $node_id 2)
            (return 0)))
        (else
          (when
            (i32.and
              (i32.eq $sv $DC_HAS_A)
              (i32.and
                (i32.and (i64.eqz $so_hi) (i64.eq $so_lo (i64.const 1114682)))
                (call $u128_is_sys_id $ss_lo $ss_hi)))
            (set $tag (call $raw_query_node_verbatim $ss_lo))
            (when (i32.eq $tag 2) (return -1))
            (when (i32.and (i32.eq $tag 1) (call $tokens_are_has_a_stmt $ret_i32_a))
              (set $sub_act (call $is_node_active $ss_lo))
              (when (i32.lt_s $sub_act 0) (return -1))
              (when (i32.eqz $sub_act)
                (call $put_active_memo $node_id 2)
                (return 0)))))))

    (call $put_active_memo $node_id 1)
    (i32.const 1))

  ;; Queries active raw tokens of `$node_id` -> `0` absent/inactive, `1` present (`$ret_i32_a = tb`), `2` err.
  (func $query_active_node_raw (param $node_id i64) (result i32)
    (local $act i32)
    (set $act (call $is_node_active $node_id))
    (when (i32.lt_s $act 0) (return 2))
    (when (i32.eqz $act) (return 0))
    (call $raw_query_node_verbatim $node_id))

  ;; Helpers for `expandInternedNodesInner`
  (func $has_any_sys_region_tok (param $tb i32) (result i32)
    (local $n i32)
    (local $i i32)
    (set $n (call $tok_count $tb))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (when (call $tok_is_sys_id $tb $i) (return 1))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 0))

  (func $is_closed_string_lit_node (param $tb i32) (result i32)
    (local $n  i32)
    (local $i  i32)
    (local $cp i32)
    (set $n (call $tok_count $tb))
    (when (i32.or (i32.lt_u $n 2) (i32.ne (call $tok_cp $tb 0) $DC_BEGIN_LITERAL)) (return 0))
    (set $i 1)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.eq $cp $DC_ESCAPE)
          (then
            (set $i (i32.add $i 2))
            (when (i32.gt_u $i $n) (return 0)))
          (else
            (when (i32.eq $cp $DC_END_LITERAL)
              (return (i32.eq (i32.add $i 1) $n)))
            (set $i (i32.add $i 1))))
        (br $lp)))
    (i32.const 0))

  (func $is_closed_comment_node (param $tb i32) (result i32)
    (local $n        i32)
    (local $cp       i32)
    (local $close_cp i32)
    (local $i        i32)
    (set $n (call $tok_count $tb))
    (when (i32.lt_u $n 2) (return 0))
    (set $cp (call $tok_cp $tb 0))
    (if (i32.or (i32.eq $cp $DC_BEGIN_SL_COMMENT) (i32.eq $cp $DC_BEGIN_SL_COMMENT_NL))
      (then (set $close_cp $DC_END_SL_COMMENT))
      (else
        (if (i32.or (i32.eq $cp $DC_BEGIN_BLK_COMMENT) (i32.eq $cp $DC_BEGIN_BLK_COMMENT_NL))
          (then (set $close_cp $DC_END_BLK_COMMENT))
          (else (return 0)))))
    (set $i 1)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.eq $cp $DC_ESCAPE)
          (then
            (set $i (i32.add $i 2))
            (when (i32.gt_u $i $n) (return 0)))
          (else
            (when (i32.eq $cp $close_cp)
              (return (i32.eq (i32.add $i 1) $n)))
            (set $i (i32.add $i 1))))
        (br $lp)))
    (i32.const 0))

  (func $is_closed_ident_node (param $tb i32) (result i32)
    (local $n  i32)
    (local $i  i32)
    (local $cp i32)
    (set $n (call $tok_count $tb))
    (when (i32.or (i32.lt_u $n 3) (i32.ne (call $tok_cp $tb 0) $DC_BEGIN_IDENTIFIER)) (return 0))
    (set $i 1)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.eq $cp $DC_ESCAPE)
          (then
            (set $i (i32.add $i 2))
            (when (i32.gt_u $i $n) (return 0)))
          (else
            (when (i32.eq $cp $DC_END_IDENTIFIER)
              (return (i32.eq (i32.add $i 1) $n)))
            (when (i32.eq $cp $DC_BEGIN_IDENTIFIER) (return 0))
            (set $i (i32.add $i 1))))
        (br $lp)))
    (i32.const 0))

  (func $is_legacy_unicode_run_node (param $tb i32) (result i32)
    (local $n i32)
    (local $i i32)
    (set $n (call $tok_count $tb))
    (when (i32.eqz $n) (return 0))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (when
          (i32.or
            (i64.ne (call $tok_hi $tb $i) (i64.const 0))
            (i64.ge_u (call $tok_lo $tb $i) (i64.const 1114112)))
          (return 0))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 1))

  (func $is_routine_named_construct (param $tb i32) (result i32)
    (local $n  i32)
    (local $i  i32)
    (local $cp i32)
    (set $n (call $tok_count $tb))
    (when (i32.lt_u $n 5) (return 0))
    (when
      (i32.or
        (i32.ne (call $tok_cp $tb 0) $DC_BEGIN_LITERAL)
        (i32.or
          (i32.ne (call $tok_cp $tb 1) $DC_BEGIN_TYPE_DEF)
          (i32.ne (call $tok_cp $tb 2) $DC_TYPE_ROUTINE)))
      (return 0))
    (set $i 3)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.eq $cp $DC_ESCAPE)
          (then
            (set $i (i32.add $i 2))
            (when (i32.gt_u $i $n) (return 0)))
          (else
            (when (i32.eq $cp $DC_END_LITERAL)
              (return (i32.eq (i32.add $i 1) $n)))
            (set $i (i32.add $i 1))))
        (br $lp)))
    (i32.const 0))

  (func $tokens_start_wasm_def (param $tb i32) (result i32)
    (when (i32.eqz (call $tok_count $tb)) (return 0))
    (when (i32.eq (call $tok_cp $tb 0) $DC_BEGIN_WASM_PROGRAM) (return 1))
    (call $is_routine_named_construct $tb))

  (func $tokens_contain_wasm_short_range (param $tb i32) (result i32)
    (local $n  i32)
    (local $i  i32)
    (local $cp i32)
    (set $n (call $tok_count $tb))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (when (i32.and (i32.ge_s $cp $DC_WASM_START) (i32.le_s $cp $DC_END_WASM_PROGRAM))
          (return 1))
        (set $i (i32.add $i 1))
        (br $lp)))
    (i32.const 0))

  (func $tokens_start_stagel_or_r (param $tb i32) (result i32)
    (local $st i32)
    (local $cp i32)
    (set $st (call $strip_leading_comments $tb))
    (when (i32.eqz (call $tok_count $st)) (return 0))
    (set $cp (call $tok_cp $st 0))
    (when (i32.eq $cp $DC_STAGE_L_INTERNAL_ITEM) (return 1))
    (i32.or
      (i32.or
        (i32.or (i32.eq $cp $DC_BEGIN_MODULE) (i32.eq $cp $DC_BEGIN_STAGER_MODULE))
        (i32.or (i32.eq $cp $DC_BEGIN_ROUTINE_DECL) (i32.eq $cp $DC_BEGIN_ROUTINE)))
      (i32.or
        (i32.or (i32.eq $cp $DC_BEGIN_POS_STRUCT_DECL) (i32.eq $cp $DC_DECLARE_BRAND_TYPE))
        (i32.or
          (i32.or (i32.eq $cp $DC_BEGIN_NAMED_STRUCT_DECL) (i32.eq $cp $DC_BEGIN_ENUM_DECL))
          (i32.or (i32.eq $cp $DC_DECLARE_CONST) (i32.eq $cp $DC_DECLARE_PUB))))))

  (func $scan_unescaped_frame_close (param $tb i32) (param $start i32) (param $n i32) (param $close_cp i32) (result i32)
    (local $i  i32)
    (local $cp i32)
    (set $i $start)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))
        (if (i32.eq $cp $DC_ESCAPE)
          (then (set $i (i32.add $i 2)))
          (else
            (when (i32.eq $cp $close_cp) (return $i))
            (set $i (i32.add $i 1))))
        (br $lp)))
    (get $n))

  (func $scan_typedef_close_before (param $tb i32) (param $after_open i32) (param $scan_end i32) (param $n i32) (result i32)
    (local $td i32)
    (local $ti i32)
    (local $cp i32)
    (set $td 1)
    (set $ti $after_open)
    (block $done
      (loop $lp
        (br_if $done (i32.or (i32.ge_u $ti $scan_end) (i32.eqz $td)))
        (set $cp (call $tok_cp $tb $ti))
        (if (i32.eq $cp $DC_ESCAPE)
          (then (set $ti (i32.add $ti 2)))
          (else
            (if (i32.eq $cp $DC_BEGIN_TYPE_DEF)
              (then (set $td (i32.add $td 1)))
              (else
                (when (i32.eq $cp $DC_END_TYPE_DEF)
                  (set $td (i32.sub $td 1))
                  (when (i32.eqz $td) (return $ti)))))
            (set $ti (i32.add $ti 1))))
        (br $lp)))
    (get $n))

  (func $format_bare_child_in_frame (param $exp_tb i32) (param $frame_close_cp i32) (param $esc_lead_ty i32) (result i32)
    (local $n        i32)
    (local $out      i32)
    (local $i        i32)
    (local $cp       i32)
    (local $nx_cp    i32)
    (local $need_esc i32)
    (set $n (call $tok_count $exp_tb))
    (set $out (call $tok_buf_new $n))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $exp_tb $i))
        (if (i32.eq $cp $DC_QUOTE_ATOM)
          (then
            (call $tok_push $out (call $tok_lo $exp_tb $i) (call $tok_hi $exp_tb $i))
            (if (i32.lt_u (i32.add $i 1) $n)
              (then
                (set $nx_cp (call $tok_cp $exp_tb (i32.add $i 1)))
                (if (i32.and (i32.eq $nx_cp $DC_ESCAPE) (i32.lt_u (i32.add $i 2) $n))
                  (then
                    (call $tok_push_cp $out $DC_ESCAPE)
                    (call $tok_push $out (call $tok_lo $exp_tb (i32.add $i 2)) (call $tok_hi $exp_tb (i32.add $i 2)))
                    (set $i (i32.add $i 3)))
                  (else
                    (when (i32.eq $nx_cp $frame_close_cp) (call $tok_push_cp $out $DC_ESCAPE))
                    (call $tok_push $out (call $tok_lo $exp_tb (i32.add $i 1)) (call $tok_hi $exp_tb (i32.add $i 1)))
                    (set $i (i32.add $i 2)))))
              (else (set $i (i32.add $i 1)))))
          (else
            (if (i32.eq $cp $DC_ESCAPE)
              (then
                (call $tok_push $out (call $tok_lo $exp_tb $i) (call $tok_hi $exp_tb $i))
                (if (i32.lt_u (i32.add $i 1) $n)
                  (then
                    (call $tok_push $out (call $tok_lo $exp_tb (i32.add $i 1)) (call $tok_hi $exp_tb (i32.add $i 1)))
                    (set $i (i32.add $i 2)))
                  (else (set $i (i32.add $i 1)))))
              (else
                (set $need_esc
                  (i32.or
                    (i32.eq $cp $frame_close_cp)
                    (i32.and
                      $esc_lead_ty
                      (i32.and
                        (i32.eqz $i)
                        (i32.or
                          (i32.ge_s (call $tok_format_id $exp_tb $i) 0)
                          (i32.eq $cp $DC_BEGIN_TYPE_DEF))))))
                (when $need_esc (call $tok_push_cp $out $DC_ESCAPE))
                (call $tok_push $out (call $tok_lo $exp_tb $i) (call $tok_hi $exp_tb $i))
                (set $i (i32.add $i 1))))))
        (br $lp)))
    (get $out))

  ;; Forward-recursive interned node expansion (`1` = ok in `$ret_i32_a`, `2` = error).
  (func $expand_bare_child_sys_toks (param $child_tb i32) (param $vis_tb i32) (result i32)
    (local $n       i32)
    (local $out     i32)
    (local $i       i32)
    (local $cp      i32)
    (local $cu      i64)
    (local $wrap_tb i32)
    (local $tag     i32)
    (when (i32.eqz (call $has_any_sys_region_tok $child_tb))
      (global.set $ret_i32_a $child_tb)
      (return 1))
    (set $n (call $tok_count $child_tb))
    (set $out (call $tok_buf_new $n))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $child_tb $i))
        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then
            (call $tok_push $out (call $tok_lo $child_tb $i) (call $tok_hi $child_tb $i))
            (if (i32.lt_u (i32.add $i 1) $n)
              (then
                (call $tok_push $out (call $tok_lo $child_tb (i32.add $i 1)) (call $tok_hi $child_tb (i32.add $i 1)))
                (set $i (i32.add $i 2)))
              (else (set $i (i32.add $i 1)))))
          (else
            (if (call $tok_is_sys_id $child_tb $i)
              (then
                (set $cu (call $tok_lo $child_tb $i))
                (if (i32.eqz (call $tok_list_contains $vis_tb $cu (i64.const 0)))
                  (then
                    (set $wrap_tb (call $tok_buf_new 4))
                    (call $tok_push_cp $wrap_tb $DC_BEGIN_LITERAL)
                    (call $tok_push_u64 $wrap_tb $cu)
                    (call $tok_push_cp $wrap_tb $DC_END_LITERAL)
                    (set $tag (call $expand_interned_nodes_inner $wrap_tb $vis_tb))
                    (when (i32.eq $tag 2) (return 2))
                    (if (i32.and (i32.eq $tag 1) (call $read_string_literal_at $ret_i32_a 0))
                      (then
                        (call $tok_extend $out $ret_i32_a)
                        (set $i (i32.add $i 1)))
                      (else
                        (call $tok_push $out (call $tok_lo $child_tb $i) (call $tok_hi $child_tb $i))
                        (set $i (i32.add $i 1)))))
                  (else
                    (call $tok_push $out (call $tok_lo $child_tb $i) (call $tok_hi $child_tb $i))
                    (set $i (i32.add $i 1)))))
              (else
                (call $tok_push $out (call $tok_lo $child_tb $i) (call $tok_hi $child_tb $i))
                (set $i (i32.add $i 1))))))
        (br $lp)))
    (global.set $ret_i32_a $out)
    (i32.const 1))

  (func $try_expand_frame_sys_tok (param $u i64) (param $vis_tb i32) (param $frame_close_cp i32) (param $esc_lead_ty i32) (result i32)
    (local $tag      i32)
    (local $child    i32)
    (local $cp0      i32)
    (local $is_stmt  i32)
    (local $is_decl  i32)
    (local $is_bare  i32)
    (local $next_vis i32)
    (when (call $tok_list_contains $vis_tb $u (i64.const 0)) (return 0))
    (set $tag (call $query_active_node_raw $u))
    (when (i32.ne $tag 1) (return $tag))
    (set $child $ret_i32_a)
    (when (i32.eqz (call $tok_count $child)) (return 0))
    (set $cp0 (call $tok_cp $child 0))
    (set $is_stmt
      (i32.or
        (i32.and (i32.ge_s $cp0 $DC_HAS_A) (i32.le_s $cp0 $DC_CROSS_REFERENCE))
        (i32.or
          (i32.or (i32.eq $cp0 $DC_HAS_VALUE) (i32.eq $cp0 $DC_SUPPORT_WIP))
          (i32.or
            (i32.eq $cp0 $DC_DISTRIBUTE_OVER_EACH)
            (i32.or
              (i32.or (i32.eq $cp0 $DC_IS_STABLE) (i32.eq $cp0 $DC_IN_CONTEXT_OF))
              (i32.or (i32.eq $cp0 $DC_IS_DETERMINISTIC) (i32.eq $cp0 $DC_IS_MEMBER_OF)))))))
    (set $is_decl (call $tokens_start_stagel_or_r $child))
    (set $is_bare
      (i32.and
        (i32.eqz $is_stmt)
        (i32.and
          (i32.eqz $is_decl)
          (i32.and
            (i32.eqz (call $tokens_start_wasm_def $child))
            (i32.and
              (i32.eqz (call $is_closed_string_lit_node $child))
              (i32.and
                (i32.eqz (call $is_closed_comment_node $child))
                (i32.eqz (call $is_closed_ident_node $child))))))))
    (when (i32.eqz $is_bare) (return 0))
    (set $next_vis (call $tok_buf_new (i32.add (call $tok_count $vis_tb) 2)))
    (call $tok_extend $next_vis $vis_tb)
    (call $tok_push_u64 $next_vis $u)
    (set $tag (call $expand_bare_child_sys_toks $child $next_vis))
    (when (i32.eq $tag 2) (return 2))
    (global.set $ret_i32_a (call $format_bare_child_in_frame $ret_i32_a $frame_close_cp $esc_lead_ty))
    (i32.const 1))

  (func $try_top_expand_interned_sys_tok (param $u i64) (param $vis_tb i32) (param $has_prev i32) (param $prev_cp i32) (result i32)
    (local $is_pref  i32)
    (local $tag      i32)
    (local $child    i32)
    (local $next_vis i32)
    (when (call $tok_list_contains $vis_tb $u (i64.const 0)) (return 0))
    (set $is_pref
      (i32.or
        (i32.or (i32.eq $prev_cp $DC_HAS_A) (i32.eq $prev_cp $DC_IS_INSTANCE_OF))
        (i32.or (i32.eq $prev_cp $DC_HAS_VALUE) (i32.eq $prev_cp $DC_IN_CONTEXT_OF))))
    (when (i32.and $has_prev (i32.or (i32.eq $prev_cp $DC_EVALUATE_VALUE_AS_ATOM) $is_pref))
      (return 0))
    (set $tag (call $query_active_node_raw $u))
    (when (i32.ne $tag 1) (return $tag))
    (set $child $ret_i32_a)
    (when
      (i32.eqz
        (i32.or
          (i32.or (call $is_closed_string_lit_node $child) (call $is_closed_comment_node $child))
          (i32.or (call $is_closed_ident_node $child) (call $is_legacy_unicode_run_node $child))))
      (return 0))
    (set $next_vis (call $tok_buf_new (i32.add (call $tok_count $vis_tb) 2)))
    (call $tok_extend $next_vis $vis_tb)
    (call $tok_push_u64 $next_vis $u)
    (call $expand_interned_nodes_inner $child $next_vis))

  (func $expand_interned_nodes_inner (param $tb i32) (param $vis_tb i32) (result i32)
    (local $n            i32)
    (local $out          i32)
    (local $in_comment   i32)
    (local $cmt_close_cp i32)
    (local $in_ident     i32)
    (local $id_has_ty    i32)
    (local $id_has_pay   i32)
    (local $in_lit       i32)
    (local $lit_is_atom  i32)
    (local $prev_cp      i32)
    (local $has_prev     i32)
    (local $i            i32)
    (local $cp           i32)
    (local $f_close      i32)
    (local $scan_end     i32)
    (local $t_end        i32)
    (local $nx1          i32)
    (local $nx2          i32)
    (local $nx3          i32)
    (local $tag          i32)

    (when (i32.eqz (call $has_any_sys_region_tok $tb))
      (global.set $ret_i32_a $tb)
      (return 1))
    (set $n (call $tok_count $tb))
    (set $out (call $tok_buf_new (i32.add $n 64)))
    (set $in_comment 0)
    (set $cmt_close_cp 0)
    (set $in_ident 0)
    (set $id_has_ty 0)
    (set $id_has_pay 0)
    (set $in_lit 0)
    (set $lit_is_atom 0)
    (set $prev_cp -1)
    (set $has_prev 0)
    (set $i 0)

    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $cp (call $tok_cp $tb $i))

        (if (i32.or (i32.eq $cp $DC_ESCAPE) (i32.eq $cp $DC_QUOTE_ATOM))
          (then
            (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
            (if (i32.lt_u (i32.add $i 1) $n)
              (then
                (call $tok_push $out (call $tok_lo $tb (i32.add $i 1)) (call $tok_hi $tb (i32.add $i 1)))
                (set $prev_cp (call $tok_cp $tb (i32.add $i 1)))
                (set $has_prev 1)
                (set $i (i32.add $i 2)))
              (else
                (set $prev_cp $cp)
                (set $has_prev 1)
                (set $i (i32.add $i 1))))
            (when $in_ident (set $id_has_pay 1)))
          (else
            (if (i32.or $in_comment (i32.or $in_ident $in_lit))
              (then
                (set $f_close
                  (if (result i32) $in_comment
                    (then (get $cmt_close_cp))
                    (else
                      (if (result i32) $in_ident
                        (then (i32.const $DC_END_IDENTIFIER))
                        (else (i32.const $DC_END_LITERAL))))))
                (if (i32.eq $cp $f_close)
                  (then
                    (set $in_comment 0)
                    (set $in_ident 0)
                    (set $id_has_ty 0)
                    (set $id_has_pay 0)
                    (set $in_lit 0)
                    (set $lit_is_atom 0)
                    (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                    (set $prev_cp $cp)
                    (set $has_prev 1)
                    (set $i (i32.add $i 1)))
                  (else
                    (if
                      (i32.and
                        (i32.or $in_comment (i32.or $in_ident (i32.eqz $lit_is_atom)))
                        (i32.and
                          (call $tok_is_sys_id $tb $i)
                          (i32.or
                            (i32.eqz $in_lit)
                            (i32.or
                              (i32.eqz $has_prev)
                              (i32.and
                                (i32.ne $prev_cp $DC_EVALUATE_VALUE_AS_ATOM)
                                (i32.ne $prev_cp $DC_TYPE_ATOM_DC))))))
                      (then
                        (set $tag
                          (call $try_expand_frame_sys_tok
                            (call $tok_lo $tb $i)
                            $vis_tb
                            $f_close
                            (i32.and $in_ident (i32.and (i32.eqz $id_has_ty) (i32.eqz $id_has_pay)))))
                        (when (i32.eq $tag 2) (return 2))
                        (if (i32.eq $tag 1)
                          (then
                            (call $tok_extend $out $ret_i32_a)
                            (when $in_ident (set $id_has_pay 1))
                            (set $prev_cp -1)
                            (set $has_prev 1)
                            (set $i (i32.add $i 1)))
                          (else
                            (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                            (when $in_ident (set $id_has_pay 1))
                            (set $prev_cp $cp)
                            (set $has_prev 1)
                            (set $i (i32.add $i 1)))))
                      (else
                        (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                        (when $in_ident (set $id_has_pay 1))
                        (set $prev_cp $cp)
                        (set $has_prev 1)
                        (set $i (i32.add $i 1)))))))
              (else
                (if (i32.or (i32.eq $cp $DC_BEGIN_SL_COMMENT) (i32.eq $cp $DC_BEGIN_SL_COMMENT_NL))
                  (then
                    (set $in_comment 1)
                    (set $cmt_close_cp $DC_END_SL_COMMENT)
                    (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                    (set $prev_cp $cp)
                    (set $has_prev 1)
                    (set $i (i32.add $i 1)))
                  (else
                    (if (i32.or (i32.eq $cp $DC_BEGIN_BLK_COMMENT) (i32.eq $cp $DC_BEGIN_BLK_COMMENT_NL))
                      (then
                        (set $in_comment 1)
                        (set $cmt_close_cp $DC_END_BLK_COMMENT)
                        (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                        (set $prev_cp $cp)
                        (set $has_prev 1)
                        (set $i (i32.add $i 1)))
                      (else
                        (if (i32.eq $cp $DC_BEGIN_IDENTIFIER)
                          (then
                            (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                            (set $in_ident 1)
                            (set $id_has_ty 0)
                            (set $id_has_pay 0)
                            (set $scan_end (call $scan_unescaped_frame_close $tb (i32.add $i 1) $n $DC_END_IDENTIFIER))
                            (if
                              (i32.and
                                (i32.lt_u $scan_end $n)
                                (i32.and
                                  (i32.ge_s (call $tok_format_id $tb (i32.add $i 1)) 0)
                                  (i32.lt_u (i32.add $i 2) $scan_end)))
                              (then
                                (call $tok_extend_range $out $tb (i32.add $i 1) (i32.add $i 2))
                                (set $id_has_ty 1)
                                (set $prev_cp -1)
                                (set $has_prev 1)
                                (set $i (i32.add $i 2)))
                              (else
                                (if
                                  (i32.and
                                    (i32.lt_u $scan_end $n)
                                    (i32.eq (call $tok_cp $tb (i32.add $i 1)) $DC_BEGIN_TYPE_DEF))
                                  (then
                                    (set $t_end (call $scan_typedef_close_before $tb (i32.add $i 2) $scan_end $n))
                                    (if (i32.lt_u (i32.add $t_end 1) $scan_end)
                                      (then
                                        (call $tok_extend_range $out $tb (i32.add $i 1) (i32.add $t_end 1))
                                        (set $id_has_ty 1)
                                        (set $prev_cp $DC_END_TYPE_DEF)
                                        (set $has_prev 1)
                                        (set $i (i32.add $t_end 1)))
                                      (else
                                        (set $prev_cp $cp)
                                        (set $has_prev 1)
                                        (set $i (i32.add $i 1)))))
                                  (else
                                    (set $prev_cp $cp)
                                    (set $has_prev 1)
                                    (set $i (i32.add $i 1)))))))
                          (else
                            (if (i32.eq $cp $DC_BEGIN_LITERAL)
                              (then
                                (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                                (set $nx1 (call $tok_cp $tb (i32.add $i 1)))
                                (set $nx2 (call $tok_cp $tb (i32.add $i 2)))
                                (set $nx3 (call $tok_cp $tb (i32.add $i 3)))
                                (if (i32.eqz (i32.and (i32.eq $nx1 $DC_BEGIN_TYPE_DEF) (i32.eq $nx2 $DC_TYPE_ROUTINE)))
                                  (then
                                    (set $in_lit 1)
                                    (set $lit_is_atom
                                      (i32.or
                                        (i32.eq $nx1 $DC_TYPE_ATOM_DC)
                                        (i32.and
                                          (i32.eq $nx1 $DC_BEGIN_TYPE_DEF)
                                          (i32.or
                                            (i32.eq $nx2 $DC_TYPE_ATOM_DC)
                                            (i32.and (i32.eq $nx2 $DC_BEGIN_LIST) (i32.eq $nx3 $DC_TYPE_ATOM_DC))))))
                                    (if (i32.and (i32.eqz $lit_is_atom) (i32.eq $nx1 $DC_BEGIN_TYPE_DEF))
                                      (then
                                        (set $scan_end (call $scan_unescaped_frame_close $tb (i32.add $i 1) $n $DC_END_LITERAL))
                                        (if (i32.lt_u $scan_end $n)
                                          (then
                                            (set $t_end (call $scan_typedef_close_before $tb (i32.add $i 2) $scan_end $n))
                                            (if (i32.lt_u $t_end $scan_end)
                                              (then
                                                (call $tok_extend_range $out $tb (i32.add $i 1) (i32.add $t_end 1))
                                                (set $prev_cp $DC_END_TYPE_DEF)
                                                (set $has_prev 1)
                                                (set $i (i32.add $t_end 1)))
                                              (else
                                                (set $prev_cp $cp)
                                                (set $has_prev 1)
                                                (set $i (i32.add $i 1)))))
                                          (else
                                            (set $prev_cp $cp)
                                            (set $has_prev 1)
                                            (set $i (i32.add $i 1)))))
                                      (else
                                        (set $prev_cp $cp)
                                        (set $has_prev 1)
                                        (set $i (i32.add $i 1)))))
                                  (else
                                    (set $prev_cp $cp)
                                    (set $has_prev 1)
                                    (set $i (i32.add $i 1)))))
                              (else
                                (if (call $tok_is_sys_id $tb $i)
                                  (then
                                    (set $tag (call $try_top_expand_interned_sys_tok (call $tok_lo $tb $i) $vis_tb $has_prev $prev_cp))
                                    (when (i32.eq $tag 2) (return 2))
                                    (if (i32.eq $tag 1)
                                      (then
                                        (call $tok_extend $out $ret_i32_a)
                                        (set $prev_cp -1)
                                        (set $has_prev 1)
                                        (set $i (i32.add $i 1)))
                                      (else
                                        (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                                        (set $prev_cp $cp)
                                        (set $has_prev 1)
                                        (set $i (i32.add $i 1)))))
                                  (else
                                    (call $tok_push $out (call $tok_lo $tb $i) (call $tok_hi $tb $i))
                                    (set $prev_cp $cp)
                                    (set $has_prev 1)
                                    (set $i (i32.add $i 1))))))))))))))))
        (br $lp)))
    (global.set $ret_i32_a $out)
    (i32.const 1))

  ;; Queries and recursively expands active graph node `$node_id` -> `0` absent/inactive, `1` present (`$ret_i32_a = tb`), `2` err.
  (func $query_active_node_expanded (param $node_id i64) (result i32)
    (local $tag    i32)
    (local $raw_tb i32)
    (local $vis_tb i32)
    (set $tag (call $query_active_node_raw $node_id))
    (when (i32.ne $tag 1) (return $tag))
    (set $raw_tb $ret_i32_a)
    (set $vis_tb (call $tok_buf_new 4))
    (call $tok_push_u64 $vis_tb $node_id)
    (call $expand_interned_nodes_inner $raw_tb $vis_tb))

  ;; Queries active exact-token matching node IDs -> `$tok_buf` of IDs (`0` on error).
  (func $query_active_exact_tokens (param $target_tb i32) (result i32)
    (local $raw_ids i32)
    (local $n       i32)
    (local $i       i32)
    (local $nid     i64)
    (local $act     i32)
    (local $out     i32)
    (set $raw_ids (call $raw_query_exact_tokens $target_tb))
    (when (i32.eqz $raw_ids) (return 0))
    (set $n (call $tok_count $raw_ids))
    (set $out (call $tok_buf_new $n))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $nid (call $tok_lo $raw_ids $i))
        (set $act (call $is_node_active $nid))
        (when (i32.lt_s $act 0) (return 0))
        (when $act (call $tok_push_u64 $out $nid))
        (set $i (i32.add $i 1))
        (br $lp)))
    (get $out))

  ;; Queries active direct 3-atom triples matching `($verb_cp, $subj?, $obj?)`.
  ;; Returns `$buf` of `TripleRec*` (`40` bytes: `+0 stmt_id: i64, +8 subj_lo, +16 subj_hi, +24 obj_lo, +32 obj_hi`), or `0` on error.
  (func $query_active_triples
    (param $verb_cp i32)
    (param $has_subj i32) (param $subj_lo i64) (param $subj_hi i64)
    (param $has_obj i32) (param $obj_lo i64) (param $obj_hi i64)
    (result i32)
    (local $req_tb i32)
    (local $posts  i32)
    (local $pn     i32)
    (local $pi     i32)
    (local $rec    i32)
    (local $sid    i64)
    (local $st     i32)
    (local $act    i32)
    (local $tr     i32)
    (local $out    i32)

    (set $req_tb (call $tok_buf_new 4))
    (call $tok_push_cp $req_tb $verb_cp)
    (when $has_subj (call $tok_push $req_tb $subj_lo $subj_hi))
    (when $has_obj (call $tok_push $req_tb $obj_lo $obj_hi))
    (set $posts (call $raw_query_all_postings $req_tb))
    (when (i32.eqz $posts) (return 0))
    (set $pn (call $buf_count_i32 $posts))
    (set $out (call $buf_new 32))
    (set $st (call $alloc 40))
    (set $pi 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $pi $pn))
        (set $rec (call $buf_get_i32 $posts $pi))
        (set $sid (i64.load $rec))
        (when (call $parse_direct_stmt (i32.load offset=8 $rec) $st)
          (when
            (i32.and
              (i32.eq (i32.load $st) $verb_cp)
              (i32.and
                (i32.or (i32.eqz $has_subj) (call $u128_eq (i64.load offset=8 $st) (i64.load offset=16 $st) $subj_lo $subj_hi))
                (i32.or (i32.eqz $has_obj) (call $u128_eq (i64.load offset=24 $st) (i64.load offset=32 $st) $obj_lo $obj_hi))))
            (set $act (call $is_node_active $sid))
            (when (i32.lt_s $act 0) (return 0))
            (when $act
              (set $tr (call $alloc 40))
              (i64.store $tr $sid)
              (i64.store offset=8 $tr (i64.load offset=8 $st))
              (i64.store offset=16 $tr (i64.load offset=16 $st))
              (i64.store offset=24 $tr (i64.load offset=24 $st))
              (i64.store offset=32 $tr (i64.load offset=32 $st))
              (call $buf_push_i32 $out $tr))))
        (set $pi (i32.add $pi 1))
        (br $lp)))
    (get $out))

  ;; Queries active reified properties (`584 subj prop_cp` -> `610 hasAId val`).
  ;; Returns `$buf` of `PropEntry*` (`24` bytes: `+0 has_a_id: i64, +8 val_lo: i64, +16 val_hi: i64`), or `0` on error.
  (func $query_multi_property (param $subj_lo i64) (param $subj_hi i64) (param $prop_cp i32) (result i32)
    (local $has_a_list i32)
    (local $hn         i32)
    (local $hi         i32)
    (local $ht         i32)
    (local $has_a_id   i64)
    (local $val_list   i32)
    (local $vn         i32)
    (local $vi         i32)
    (local $vt         i32)
    (local $pe         i32)
    (local $out        i32)

    (set $has_a_list (call $query_active_triples $DC_HAS_A 1 $subj_lo $subj_hi 1 (i64.extend_i32_u $prop_cp) (i64.const 0)))
    (when (i32.eqz $has_a_list) (return 0))
    (set $hn (call $buf_count_i32 $has_a_list))
    (set $out (call $buf_new 32))
    (set $hi 0)
    (block $hdone
      (loop $hlp
        (br_if $hdone (i32.ge_u $hi $hn))
        (set $ht (call $buf_get_i32 $has_a_list $hi))
        (set $has_a_id (i64.load $ht))
        (set $val_list (call $query_active_triples $DC_HAS_VALUE 1 $has_a_id (i64.const 0) 0 (i64.const 0) (i64.const 0)))
        (when (i32.eqz $val_list) (return 0))
        (set $vn (call $buf_count_i32 $val_list))
        (set $vi 0)
        (block $vdone
          (loop $vlp
            (br_if $vdone (i32.ge_u $vi $vn))
            (set $vt (call $buf_get_i32 $val_list $vi))
            (set $pe (call $alloc 24))
            (i64.store $pe $has_a_id)
            (i64.store offset=8 $pe (i64.load offset=24 $vt))
            (i64.store offset=16 $pe (i64.load offset=32 $vt))
            (call $buf_push_i32 $out $pe)
            (set $vi (i32.add $vi 1))
            (br $vlp)))
        (set $hi (i32.add $hi 1))
        (br $hlp)))
    (get $out))

  (func $has_any_context_qualifier (param $has_a_id i64) (result i32)
    (local $ctx_list i32)
    (set $ctx_list (call $query_active_triples $DC_IN_CONTEXT_OF 1 $has_a_id (i64.const 0) 0 (i64.const 0) (i64.const 0)))
    (when (i32.eqz $ctx_list) (return -1))
    (i32.gt_u (call $buf_count_i32 $ctx_list) 0))

  ;; Lazily loads all active `(Dc 2737, subj, Dc 2006)` (`IsMemberOf StageLInternalItem`)
  ;; entity IDs into a cached `$u128_set` (`0` on error).
  (func $get_stagel_internal_set (result i32)
    (local $trs i32)
    (local $n   i32)
    (local $i   i32)
    (local $tr  i32)
    (local $s   i32)
    (when (global.get $sl_int_loaded) (return (global.get $sl_int_set)))
    (set $trs
      (call $query_active_triples
        $DC_IS_MEMBER_OF
        0 (i64.const 0) (i64.const 0)
        1 (i64.extend_i32_u (i32.const $DC_STAGE_L_INTERNAL_ITEM)) (i64.const 0)))
    (when (i32.eqz $trs) (return 0))
    (set $s (call $u128_set_new))
    (set $n (call $buf_count_i32 $trs))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $tr (call $buf_get_i32 $trs $i))
        (call $u128_set_insert $s (i64.load offset=8 $tr) (i64.load offset=16 $tr))
        (set $i (i32.add $i 1))
        (br $lp)))
    (global.set $sl_int_set $s)
    (global.set $sl_int_loaded 1)
    (get $s))

  ;; Prepends `Dc 2006` (`StageLInternalItem`) to `$raw_tb` when `($subj_lo, $subj_hi)`
  ;; is a member of `$sl_set`.
  (func $prepend_stagel_internal_if_member (param $subj_lo i64) (param $subj_hi i64) (param $sl_set i32) (param $raw_tb i32) (result i32)
    (local $st    i32)
    (local $first i32)
    (local $out   i32)
    (when (i32.eqz (call $u128_set_contains $sl_set $subj_lo $subj_hi))
      (return $raw_tb))
    (set $st (call $strip_leading_comments $raw_tb))
    (when (i32.eqz (call $tok_count $st)) (return $raw_tb))
    (set $first (call $tok_cp $st 0))
    (when
      (i32.or
        (i32.eq $first $DC_STAGE_L_INTERNAL_ITEM)
        (i32.or (i32.eq $first $DC_BEGIN_MODULE) (i32.eq $first $DC_BEGIN_STAGER_MODULE)))
      (return $raw_tb))
    (set $out (call $tok_buf_new (i32.add (call $tok_count $st) 1)))
    (call $tok_push_cp $out $DC_STAGE_L_INTERNAL_ITEM)
    (call $tok_extend $out $st)
    (get $out))

  ;; Expands Cartesian combinations of per-segment `u64` ID `$tok_buf`s -> `$buf` of `$tok_buf`s.
  (func $expand_id_combos (param $per_seg_b i32) (result i32)
    (local $sn      i32)
    (local $si      i32)
    (local $acc     i32)
    (local $choices i32)
    (local $cn      i32)
    (local $an      i32)
    (local $ai      i32)
    (local $ci      i32)
    (local $next    i32)
    (local $pref    i32)
    (local $comb    i32)
    (set $sn (call $buf_count_i32 $per_seg_b))
    (set $acc (call $buf_new 16))
    (call $buf_push_i32 $acc (call $tok_buf_new 4))
    (set $si 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $si $sn))
        (set $choices (call $buf_get_i32 $per_seg_b $si))
        (set $cn (call $tok_count $choices))
        (when (i32.eqz $cn) (return (call $buf_new 4)))
        (set $an (call $buf_count_i32 $acc))
        (set $next (call $buf_new (i32.shl (i32.mul $an $cn) 2)))
        (set $ai 0)
        (block $adone
          (loop $alp
            (br_if $adone (i32.ge_u $ai $an))
            (set $pref (call $buf_get_i32 $acc $ai))
            (set $ci 0)
            (block $cdone
              (loop $clp
                (br_if $cdone (i32.ge_u $ci $cn))
                (set $comb (call $tok_buf_new (i32.add (call $tok_count $pref) 1)))
                (call $tok_extend $comb $pref)
                (call $tok_push $comb (call $tok_lo $choices $ci) (call $tok_hi $choices $ci))
                (call $buf_push_i32 $next $comb)
                (set $ci (i32.add $ci 1))
                (br $clp)))
            (set $ai (i32.add $ai 1))
            (br $alp)))
        (set $acc $next)
        (set $si (i32.add $si 1))
        (br $lp)))
    (get $acc))

  ;; Queries the union of active FilePath context node IDs matching `$segs_b` -> `$tok_buf` of IDs (`0` on error).
  (func $find_filepath_context_nodes (param $segs_b i32) (result i32)
    (local $sn         i32)
    (local $si         i32)
    (local $seg        i32)
    (local $str_per    i32)
    (local $uni_per    i32)
    (local $lit_tb     i32)
    (local $uni_tb     i32)
    (local $bi         i32)
    (local $blen       i32)
    (local $ids        i32)
    (local $str_combos i32)
    (local $uni_combos i32)
    (local $found      i32)
    (local $hm         i32)
    (local $ci         i32)
    (local $cn         i32)
    (local $q_tb       i32)
    (local $ki         i32)
    (local $kn         i32)

    (set $sn (call $buf_count_i32 $segs_b))
    (set $str_per (call $buf_new 16))
    (set $uni_per (call $buf_new 16))
    (set $si 0)
    (block $sdone
      (loop $slp
        (br_if $sdone (i32.ge_u $si $sn))
        (set $seg (call $buf_get_i32 $segs_b $si))
        (set $lit_tb (call $tok_buf_new 16))
        (call $tok_push_string_lit_ascii $lit_tb $seg)
        (set $ids (call $query_active_exact_tokens $lit_tb))
        (when (i32.eqz $ids) (return 0))
        (call $buf_push_i32 $str_per $ids)

        (set $blen (i32.load offset=4 $seg))
        (set $uni_tb (call $tok_buf_new (i32.add $blen 2)))
        (set $bi 0)
        (block $bdone
          (loop $blp
            (br_if $bdone (i32.ge_u $bi $blen))
            (call $tok_push_cp $uni_tb (i32.load8_u (i32.add (i32.load $seg) $bi)))
            (set $bi (i32.add $bi 1))
            (br $blp)))
        (set $ids (call $query_active_exact_tokens $uni_tb))
        (when (i32.eqz $ids) (return 0))
        (call $buf_push_i32 $uni_per $ids)

        (set $si (i32.add $si 1))
        (br $slp)))

    (set $str_combos (call $expand_id_combos $str_per))
    (set $uni_combos (call $expand_id_combos $uni_per))
    (set $found (call $tok_buf_new 8))
    (set $hm 0)
    (block $hdone
      (loop $hlp
        (br_if $hdone (i32.ge_u $hm 5))
        (when (i32.and (i32.eq $hm 2) (i32.gt_u (call $tok_count $found) 0))
          (br $hdone))
        (set $cn (call $buf_count_i32 $str_combos))
        (set $ci 0)
        (block $c1done
          (loop $c1lp
            (br_if $c1done (i32.ge_u $ci $cn))
            (set $q_tb (call $encode_filepath_variant $segs_b (call $buf_get_i32 $str_combos $ci) 1 $hm))
            (set $ids (call $query_active_exact_tokens $q_tb))
            (when (i32.eqz $ids) (return 0))
            (set $kn (call $tok_count $ids))
            (set $ki 0)
            (block $k1done
              (loop $k1lp
                (br_if $k1done (i32.ge_u $ki $kn))
                (call $tok_push_unique $found (call $tok_lo $ids $ki) (call $tok_hi $ids $ki))
                (set $ki (i32.add $ki 1))
                (br $k1lp)))
            (set $ci (i32.add $ci 1))
            (br $c1lp)))

        (set $cn (call $buf_count_i32 $uni_combos))
        (set $ci 0)
        (block $c2done
          (loop $c2lp
            (br_if $c2done (i32.ge_u $ci $cn))
            (set $q_tb (call $encode_filepath_variant $segs_b (call $buf_get_i32 $uni_combos $ci) 2 $hm))
            (set $ids (call $query_active_exact_tokens $q_tb))
            (when (i32.eqz $ids) (return 0))
            (set $kn (call $tok_count $ids))
            (set $ki 0)
            (block $k2done
              (loop $k2lp
                (br_if $k2done (i32.ge_u $ki $kn))
                (call $tok_push_unique $found (call $tok_lo $ids $ki) (call $tok_hi $ids $ki))
                (set $ki (i32.add $ki 1))
                (br $k2lp)))
            (set $ci (i32.add $ci 1))
            (br $c2lp)))

        (set $q_tb (call $encode_filepath_variant $segs_b 0 0 $hm))
        (set $ids (call $query_active_exact_tokens $q_tb))
        (when (i32.eqz $ids) (return 0))
        (set $kn (call $tok_count $ids))
        (set $ki 0)
        (block $k0done
          (loop $k0lp
            (br_if $k0done (i32.ge_u $ki $kn))
            (call $tok_push_unique $found (call $tok_lo $ids $ki) (call $tok_hi $ids $ki))
            (set $ki (i32.add $ki 1))
            (br $k0lp)))

        (set $hm (i32.add $hm 1))
        (br $hlp)))
    (get $found))

  ;; Returns `0` (`Dc 1963`) if `Dc 1963` exists in the active snapshot, `2` (legacy `Dc 511 f229`) on pre-`1963` pins, or `-1` on query error.
  (func $snapshot_module_path_hdr_mode (result i32)
    (local $trs i32)
    (set $trs
      (call $query_active_triples
        $DC_HAS_A
        1 (i64.extend_i32_u (i32.const $DC_EM3_MODULE_PATH)) (i64.const 0)
        0 (i64.const 0) (i64.const 0)))
    (when (i32.eqz $trs) (return -1))
    (if (result i32) (i32.gt_u (call $buf_count_i32 $trs) 0)
      (then (i32.const 0))
      (else (i32.const 2))))

  ;; Resolves active pure Stage 1 decomposition (`611`, `571`, `614`, or `Dc 2240` self) for `($subj_lo, $subj_hi)`.
  ;; Returns `0` absent, `1` present (`$ret_i32_a = tb`), `2` error.
  (func $resolve_stage1_decomp (param $subj_lo i64) (param $subj_hi i64) (result i32)
    (local $p_idx   i32)
    (local $pred_cp i32)
    (local $props   i32)
    (local $pn      i32)
    (local $pi      i32)
    (local $pe      i32)
    (local $qc      i32)
    (local $nid_lo  i64)
    (local $nid_hi  i64)
    (local $tag     i32)
    (local $raw_tb  i32)
    (local $vis_tb  i32)
    (local $st_self i32)

    (set $p_idx 0)
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $p_idx 3))
        (set $pred_cp
          (if (result i32) (i32.eqz $p_idx)
            (then (i32.const $DC_CANONICAL_DECOMP))
            (else
              (if (result i32) (i32.eq $p_idx 1)
                (then (i32.const $DC_DECOMPOSITION))
                (else (i32.const $DC_SEMANTIC_DECOMP))))))
        (set $props (call $query_multi_property $subj_lo $subj_hi $pred_cp))
        (when (i32.eqz $props) (return 2))
        (set $pn (call $buf_count_i32 $props))
        (set $pi 0)
        (block $idone
          (loop $ilp
            (br_if $idone (i32.ge_u $pi $pn))
            (set $pe (call $buf_get_i32 $props $pi))
            (set $qc (call $has_any_context_qualifier (i64.load $pe)))
            (when (i32.lt_s $qc 0) (return 2))
            (when (i32.eqz $qc)
              (set $nid_lo (i64.load offset=8 $pe))
              (set $nid_hi (i64.load offset=16 $pe))
              (when (call $u128_is_sys_id $nid_lo $nid_hi)
                (set $tag (call $query_active_node_raw $nid_lo))
                (when (i32.eq $tag 2) (return 2))
                (when (i32.eq $tag 1)
                  (set $raw_tb $ret_i32_a)
                  (when (i32.eqz (call $raw_tokens_have_stager_marker $raw_tb))
                    (set $vis_tb (call $tok_buf_new 4))
                    (call $tok_push_u64 $vis_tb $nid_lo)
                    (set $tag (call $expand_interned_nodes_inner $raw_tb $vis_tb))
                    (when (i32.eq $tag 2) (return 2))
                    (when (i32.and (i32.eq $tag 1) (call $tokens_start_stagel_or_r $ret_i32_a))
                      (return 1))))))
            (set $pi (i32.add $pi 1))
            (br $ilp)))
        (set $p_idx (i32.add $p_idx 1))
        (br $plp)))

    (when (call $u128_is_sys_id $subj_lo $subj_hi)
      (set $tag (call $query_active_node_raw $subj_lo))
      (when (i32.eq $tag 2) (return 2))
      (when (i32.eq $tag 1)
        (set $raw_tb $ret_i32_a)
        (when (i32.eqz (call $raw_tokens_have_stager_marker $raw_tb))
          (set $vis_tb (call $tok_buf_new 4))
          (call $tok_push_u64 $vis_tb $subj_lo)
          (set $tag (call $expand_interned_nodes_inner $raw_tb $vis_tb))
          (when (i32.eq $tag 2) (return 2))
          (when (i32.eq $tag 1)
            (set $st_self (call $strip_leading_comments $ret_i32_a))
            (when (i32.and (i32.gt_u (call $tok_count $st_self) 0) (i32.eq (call $tok_cp $st_self 0) $DC_BEGIN_ROUTINE))
              (return 1))))))
    (i32.const 0))

  (func $extract_ascii_from_node_tokens (param $str_tb i32) (result i32)
    (local $chars i32)
    (local $n     i32)
    (local $i     i32)
    (local $out   i32)
    (local $lo    i64)
    (if (i32.and (call $read_escaped_literal $str_tb 0) (i32.eq $ret_i32_a $DC_TYPE_STRING))
      (then (set $chars $ret_i32_b))
      (else (set $chars $str_tb)))
    (set $n (call $tok_count $chars))
    (set $out (call $buf_new (i32.add $n 4)))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $lo (call $tok_lo $chars $i))
        (when
          (i32.and
            (i64.eqz (call $tok_hi $chars $i))
            (i32.and (i64.gt_u $lo (i64.const 0)) (i64.lt_u $lo (i64.const 128))))
          (call $buf_push_u8 $out (i32.wrap_i64 $lo)))
        (set $i (i32.add $i 1))
        (br $lp)))
    (get $out))

  ;; Resolves ASCII routine identifier from `$has_a_id` (`0` on error, empty `$buf` if none).
  (func $resolve_has_a_value_ascii (param $has_a_id i64) (result i32)
    (local $vals   i32)
    (local $vn     i32)
    (local $vi     i32)
    (local $vt     i32)
    (local $val_lo i64)
    (local $val_hi i64)
    (local $tag    i32)
    (local $cand   i32)
    (set $vals (call $query_active_triples $DC_HAS_VALUE 1 $has_a_id (i64.const 0) 0 (i64.const 0) (i64.const 0)))
    (when (i32.eqz $vals) (return 0))
    (set $vn (call $buf_count_i32 $vals))
    (set $vi 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $vi $vn))
        (set $vt (call $buf_get_i32 $vals $vi))
        (set $val_lo (i64.load offset=24 $vt))
        (set $val_hi (i64.load offset=32 $vt))
        (when (call $u128_is_sys_id $val_lo $val_hi)
          (set $tag (call $query_active_node_expanded $val_lo))
          (when (i32.eq $tag 2) (return 0))
          (when (i32.eq $tag 1)
            (set $cand (call $extract_ascii_from_node_tokens $ret_i32_a))
            (when (call $is_valid_routine_ident $cand)
              (return $cand))))
        (set $vi (i32.add $vi 1))
        (br $lp)))
    (call $buf_new 8))

  ;; Resolves entity's `Dc 574` programmatic identifier as ASCII (`0` on error, empty `$buf` if none).
  (func $resolve_entity_prog_ident_ascii (param $subj_lo i64) (param $subj_hi i64) (result i32)
    (local $props  i32)
    (local $pn     i32)
    (local $pi     i32)
    (local $pe     i32)
    (local $val_lo i64)
    (local $val_hi i64)
    (local $tag    i32)
    (local $cand   i32)
    (set $props (call $query_multi_property $subj_lo $subj_hi $DC_PROGRAMMATIC_IDENT))
    (when (i32.eqz $props) (return 0))
    (set $pn (call $buf_count_i32 $props))
    (set $pi 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $pi $pn))
        (set $pe (call $buf_get_i32 $props $pi))
        (set $val_lo (i64.load offset=8 $pe))
        (set $val_hi (i64.load offset=16 $pe))
        (when (call $u128_is_sys_id $val_lo $val_hi)
          (set $tag (call $query_active_node_expanded $val_lo))
          (when (i32.eq $tag 2) (return 0))
          (when (i32.eq $tag 1)
            (set $cand (call $extract_ascii_from_node_tokens $ret_i32_a))
            (when (call $is_valid_routine_ident $cand)
              (return $cand))))
        (set $pi (i32.add $pi 1))
        (br $lp)))
    (call $buf_new 8))

  ;; ---------------------------------------------------------------------------
  ;; 5. Stage 1 Module Unpacking, Transitive Bundling, & Stage 0 KV-Map Prepender
  ;; ---------------------------------------------------------------------------

  ;; `GraphDeclItem` layout (`48` bytes):
  ;;   `+0  subj_lo: i64`
  ;;   `+8  subj_hi: i64`
  ;;   `+16 was_pub: i32`
  ;;   `+20 has_buf: i32`
  ;;   `+24 cat_rank: i32` (`0` = type, `1` = const/val, `2` = routine)
  ;;   `+28 use_keys_b: i32` (`$buf` of byte `$buf`s)
  ;;   `+32 use_toks_tb: i32`
  ;;   `+36 local_dcs_tb: i32`
  ;;   `+40 ref_dcs_tb: i32`
  ;;   `+44 decl_toks_tb: i32`
  ;;
  ;; `BundledMod` layout (`56` bytes):
  ;;   `+0  is_caller: i32`
  ;;   `+4  was_pub: i32`
  ;;   `+8  has_buf: i32`
  ;;   `+12 is_real_ns: i32`
  ;;   `+16 is_anchor: i32`
  ;;   `+20 ns_key_b: i32`
  ;;   `+24 ns_segs_b: i32`
  ;;   `+28 use_keys_b: i32`
  ;;   `+32 use_toks_tb: i32`
  ;;   `+36 local_dcs_tb: i32`
  ;;   `+40 ref_dcs_tb: i32`
  ;;   `+44 items_b: i32`
  ;;   `+48 tokens_tb: i32`

  ;; Parses one pure Stage 1 `Dc 2192 .. Dc 2193` module starting at `$pos` in `$tb`.
  ;; Returns `BundledMod*` (`0` if invalid or StageR), setting `$ret_i32_c = mod_end`.
  (func $parse_stage1_module_at (param $tb i32) (param $pos i32) (param $is_caller i32) (result i32)
    (local $n         i32)
    (local $open_pos  i32)
    (local $mod_end   i32)
    (local $mod_slice i32)
    (local $p         i32)
    (local $ns_key    i32)
    (local $ns_segs   i32)
    (local $use_keys  i32)
    (local $cp        i32)
    (local $body_end  i32)
    (local $locs      i32)
    (local $refs      i32)
    (local $has_buf   i32)
    (local $bm        i32)

    (set $n (call $tok_count $tb))
    (set $open_pos (call $skip_all_comments $tb $pos))
    (when (i32.ge_u $open_pos $n) (return 0))
    (when (i32.ne (call $tok_cp $tb $open_pos) $DC_BEGIN_MODULE) (return 0))
    (set $mod_end (call $skip_balanced_frame $tb $open_pos $DC_BEGIN_MODULE $DC_END_MODULE))
    (when (i32.or (i32.gt_u $mod_end $n) (i32.ne (call $tok_cp $tb (i32.sub $mod_end 1)) $DC_END_MODULE))
      (return 0))
    (set $mod_slice (call $tok_slice $tb $open_pos $mod_end))
    (set $p (call $skip_all_comments $tb (i32.add $open_pos 1)))
    (set $ns_key (call $buf_new 8))
    (set $ns_segs (call $buf_new 8))
    (when (i32.ge_u $p $mod_end) (return 0))
    (if (i32.eq (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT)
      (then (set $p (i32.add $p 1)))
      (else
        (when (i32.ne (call $tok_cp $tb $p) $DC_NAMESPACE_DECL) (return 0))
        (when (i32.eqz (call $read_filepath_segs $tb (i32.add $p 1))) (return 0))
        (set $ns_segs $ret_i32_a)
        (set $ns_key (call $join_ns_segs $ns_segs))
        (set $p $ret_i32_b)))

    (set $use_keys (call $buf_new 16))
    (block $udone
      (loop $ulp
        (set $p (call $skip_all_comments $tb $p))
        (br_if $udone (i32.or (i32.ge_u $p $mod_end) (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_USE_IMPORT)))
        (when (i32.eqz (call $read_filepath_segs $tb (i32.add $p 1))) (return 0))
        (call $buf_push_i32 $use_keys (call $join_ns_segs $ret_i32_a))
        (set $p (call $skip_all_comments $tb $ret_i32_b))
        (block $idone
          (loop $ilp
            (br_if $idone (i32.ge_u $p $mod_end))
            (set $cp (call $tok_cp $tb $p))
            (when (i32.eq $cp $DC_END_USE_IMPORT)
              (set $p (i32.add $p 1))
              (br $idone))
            (when (i32.ne $cp $DC_USE_IMPORT_ITEM) (return 0))
            (set $p (i32.add $p 1))
            (br_if $idone (i32.ge_u $p $mod_end))
            (if (i32.eq (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER)
              (then
                (when (i32.eqz (call $read_ident_bytes $tb $p)) (return 0))
                (set $p $ret_i32_b))
              (else
                (when (i32.eqz (call $read_tok_atom $tb $p)) (return 0))
                (set $p $ret_i32_a)))
            (when (i32.lt_u $p $mod_end)
              (if (i32.eq (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT)
                (then (set $p (i32.add $p 1)))
                (else
                  (when (i32.eqz (call $read_ident_bytes $tb $p)) (return 0))
                  (set $p $ret_i32_b))))
            (br $ilp)))
        (br $ulp)))

    (set $body_end (i32.sub $mod_end 1))
    (set $locs (call $collect_local_dcs_and_stager_flag $tb $p $body_end))
    (when $ret_i32_b (return 0)) ;; StageR construct inside Stage 1 module
    (set $refs (call $scan_dc_refs_in_range $tb (i32.add $open_pos 1) $body_end))
    (set $has_buf (call $tokens_has_buf_dc $tb $p $body_end))

    (set $bm (call $alloc 56))
    (i32.store $bm $is_caller)
    (i32.store offset=4 $bm 1)
    (i32.store offset=8 $bm $has_buf)
    (i32.store offset=12 $bm 0)
    (i32.store offset=16 $bm 1)
    (i32.store offset=20 $bm $ns_key)
    (i32.store offset=24 $bm $ns_segs)
    (i32.store offset=28 $bm $use_keys)
    (i32.store offset=32 $bm (call $tok_buf_new 4))
    (i32.store offset=36 $bm $locs)
    (i32.store offset=40 $bm $refs)
    (i32.store offset=44 $bm (call $buf_new 4))
    (i32.store offset=48 $bm $mod_slice)
    (global.set $ret_i32_c $mod_end)
    (get $bm))

  ;; Parses a multi-module Stage 1 caller stream starting at `$start_pos` in `$tb`.
  ;; Returns `$buf` of `BundledMod*`, or `0` if invalid.
  (func $parse_caller_module_stream (param $tb i32) (param $start_pos i32) (result i32)
    (local $n    i32)
    (local $p    i32)
    (local $mods i32)
    (local $bm   i32)
    (set $n (call $tok_count $tb))
    (set $p $start_pos)
    (set $mods (call $buf_new 16))
    (block $done
      (loop $lp
        (set $p (call $skip_all_comments $tb $p))
        (br_if $done (i32.ge_u $p $n))
        (set $bm (call $parse_stage1_module_at $tb $p 1))
        (when (i32.eqz $bm) (return 0))
        (call $buf_push_i32 $mods $bm)
        (set $p $ret_i32_c)
        (br $lp)))
    (when (i32.eqz (call $buf_count_i32 $mods)) (return 0))
    (get $mods))

  ;; Inspects top-level declaration header at `$tb[0]`.
  ;; Returns `1` on success, setting `$ret_i32_a = was_pub`, `$ret_i32_b = cat_rank`.
  (func $inspect_top_decl_meta (param $tb i32) (result i32)
    (local $n        i32)
    (local $i        i32)
    (local $head     i32)
    (local $was_pub  i32)
    (local $cat_rank i32)
    (local $p        i32)
    (set $n (call $tok_count $tb))
    (set $i (call $skip_all_comments $tb 0))
    (when (i32.ge_u $i $n) (return 0))
    (when (i32.eq (call $tok_cp $tb $i) $DC_STAGE_L_INTERNAL_ITEM)
      (set $i (call $skip_all_comments $tb (i32.add $i 1)))
      (when (i32.ge_u $i $n) (return 0)))
    (set $head (call $tok_cp $tb $i))
    (when (i32.or (i32.eq $head $DC_DECLARE_CONST) (i32.eq $head $DC_DECLARE_PUB))
      (set $was_pub (i32.eq $head $DC_DECLARE_PUB))
      (set $p (i32.add $i 1))
      (when (i32.eqz (call $read_tok_opt_atom $tb $p)) (return 0))
      (set $p (call $skip_token_dc_type $tb $ret_i32_a))
      (when (i32.ge_u $p $n) (return 0))
      (when (i32.ne (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT)
        (when (i32.ne (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER) (return 0))
        (when (i32.eqz (call $read_ident_bytes $tb $p)) (return 0)))
      (global.set $ret_i32_a $was_pub)
      (global.set $ret_i32_b 1)
      (return 1))
    (when
      (i32.or
        (i32.or (i32.eq $head $DC_BEGIN_ROUTINE_DECL) (i32.eq $head $DC_BEGIN_POS_STRUCT_DECL))
        (i32.or
          (i32.eq $head $DC_DECLARE_BRAND_TYPE)
          (i32.or (i32.eq $head $DC_BEGIN_NAMED_STRUCT_DECL) (i32.eq $head $DC_BEGIN_ENUM_DECL))))
      (set $p (i32.add $i 1))
      (set $was_pub 0)
      (when (i32.lt_u $p $n)
        (when (i32.eq (call $tok_cp $tb $p) $DC_BOOLEAN_TRUE) (set $was_pub 1))
        (set $p (i32.add $p 1)))
      (when (i32.eq $head $DC_DECLARE_BRAND_TYPE) (set $p (i32.add $p 1)))
      (set $cat_rank
        (if (result i32) (i32.eq $head $DC_BEGIN_ROUTINE_DECL)
          (then (i32.const 2))
          (else (i32.const 0))))
      (global.set $ret_i32_a $was_pub)
      (global.set $ret_i32_b $cat_rank)
      (return 1))
    (i32.const 0))

  ;; Unpacks pure Stage 1 graph entry tokens into `$buf` of `GraphDeclItem*` (`0` if invalid; empty `$buf` if StageR).
  (func $unpack_stage1_entry_tokens (param $subj_lo i64) (param $subj_hi i64) (param $raw_tb i32) (result i32)
    (local $tb         i32)
    (local $n          i32)
    (local $first      i32)
    (local $bm         i32)
    (local $bp         i32)
    (local $use_start  i32)
    (local $use_slice  i32)
    (local $body_slice i32)
    (local $was_pub    i32)
    (local $cat_rank   i32)
    (local $locs       i32)
    (local $cleaned    i32)
    (local $it         i32)
    (local $out        i32)

    (set $tb (call $strip_leading_comments $raw_tb))
    (set $n (call $tok_count $tb))
    (when (i32.eqz $n) (return 0))
    (set $first (call $tok_cp $tb 0))
    (set $out (call $buf_new 8))
    (when (i32.eq $first $DC_BEGIN_STAGER_MODULE)
      (return $out))
    (when (i32.eq $first $DC_BEGIN_MODULE)
      (set $bm (call $parse_stage1_module_at $tb 0 0))
      (when (i32.eqz $bm) (return $out))
      (set $bp (call $skip_all_comments $tb 1))
      (when (i32.lt_u $bp $n)
        (if (i32.eq (call $tok_cp $tb $bp) $DC_OPTIONAL_ABSENT)
          (then (set $bp (i32.add $bp 1)))
          (else
            (when (i32.eq (call $tok_cp $tb $bp) $DC_NAMESPACE_DECL)
              (when (call $read_filepath_segs $tb (i32.add $bp 1))
                (set $bp $ret_i32_b))))))
      (set $use_start $bp)
      (block $udone
        (loop $ulp
          (set $bp (call $skip_all_comments $tb $bp))
          (br_if $udone (i32.or (i32.ge_u $bp $n) (i32.ne (call $tok_cp $tb $bp) $DC_BEGIN_USE_IMPORT)))
          (set $bp (call $skip_balanced_frame $tb $bp $DC_BEGIN_USE_IMPORT $DC_END_USE_IMPORT))
          (br $ulp)))
      (set $use_slice (call $tok_slice $tb $use_start $bp))
      (set $body_slice (call $strip_all_routine_test_blocks (call $tok_slice $tb $bp (i32.sub $n 1))))
      (set $it (call $alloc 48))
      (i64.store $it $subj_lo)
      (i64.store offset=8 $it $subj_hi)
      (i32.store offset=16 $it 1)
      (i32.store offset=20 $it (i32.load offset=8 $bm))
      (i32.store offset=24 $it 2)
      (i32.store offset=28 $it (i32.load offset=28 $bm))
      (i32.store offset=32 $it $use_slice)
      (i32.store offset=36 $it (i32.load offset=36 $bm))
      (i32.store offset=40 $it (i32.load offset=40 $bm))
      (i32.store offset=44 $it $body_slice)
      (call $buf_push_i32 $out $it)
      (return $out))

    (when (i32.eqz (call $inspect_top_decl_meta $tb)) (return 0))
    (set $was_pub $ret_i32_a)
    (set $cat_rank $ret_i32_b)
    (set $locs (call $collect_local_dcs_and_stager_flag $tb 0 $n))
    (when $ret_i32_b (return $out)) ;; StageR declaration skipped in Stage 1
    (call $tok_push_unique $locs $subj_lo $subj_hi)
    (set $cleaned (call $strip_routine_test_blocks $tb))
    (set $it (call $alloc 48))
    (i64.store $it $subj_lo)
    (i64.store offset=8 $it $subj_hi)
    (i32.store offset=16 $it $was_pub)
    (i32.store offset=20 $it (call $tokens_has_buf_dc $cleaned 0 (call $tok_count $cleaned)))
    (i32.store offset=24 $it $cat_rank)
    (i32.store offset=28 $it (call $buf_new 4))
    (i32.store offset=32 $it (call $tok_buf_new 4))
    (i32.store offset=36 $it $locs)
    (i32.store offset=40 $it (call $scan_dc_refs_in_range $cleaned 0 (call $tok_count $cleaned)))
    (i32.store offset=44 $it $cleaned)
    (call $buf_push_i32 $out $it)
    (get $out))

  ;; Insertion-sorts `$items_b` (`GraphDeclItem*`) by `(cat_rank, subj_id)`.
  (func $sort_graph_decl_items (param $items_b i32) (result i32)
    (local $n       i32)
    (local $arr     i32)
    (local $i       i32)
    (local $j       i32)
    (local $jm1     i32)
    (local $key     i32)
    (local $prev    i32)
    (local $earlier i32)
    (set $n (call $buf_count_i32 $items_b))
    (when (i32.le_u $n 1) (return $items_b))
    (set $arr (call $buf_new (i32.shl $n 2)))
    (call $buf_push_bytes $arr (i32.load $items_b) (i32.load offset=4 $items_b))
    (set $i 1)
    (block $idone
      (loop $ilp
        (br_if $idone (i32.ge_u $i $n))
        (set $key (call $buf_get_i32 $arr $i))
        (set $j $i)
        (block $jdone
          (loop $jlp
            (br_if $jdone (i32.eqz $j))
            (set $jm1 (i32.sub $j 1))
            (set $prev (call $buf_get_i32 $arr $jm1))
            (set $earlier
              (i32.or
                (i32.lt_u (i32.load offset=24 $key) (i32.load offset=24 $prev))
                (i32.and
                  (i32.eq (i32.load offset=24 $key) (i32.load offset=24 $prev))
                  (call $u128_lt
                    (i64.load $key) (i64.load offset=8 $key)
                    (i64.load $prev) (i64.load offset=8 $prev)))))
            (br_if $jdone (i32.eqz $earlier))
            (call $buf_set_i32 $arr $j $prev)
            (set $j $jm1)
            (br $jlp)))
        (call $buf_set_i32 $arr $j $key)
        (set $i (i32.add $i 1))
        (br $ilp)))
    (get $arr))

  ;; Loads pure Stage 1 `BundledMod*` list for namespace `$segs_b` (`0` on error).
  (func $load_stage1_namespace_modules (param $segs_b i32) (result i32)
    (local $ns_key    i32)
    (local $fp_ids    i32)
    (local $fn_cnt    i32)
    (local $fi        i32)
    (local $ctx_id    i64)
    (local $in_ctx    i32)
    (local $cn        i32)
    (local $ci        i32)
    (local $ct        i32)
    (local $has_a_lo  i64)
    (local $has_a_hi  i64)
    (local $tag       i32)
    (local $st_tb     i32)
    (local $subj_lo   i64)
    (local $subj_hi   i64)
    (local $ent_tb    i32)
    (local $ent_st    i32)
    (local $ident_b   i32)
    (local $unp       i32)
    (local $un        i32)
    (local $ui        i32)
    (local $it        i32)
    (local $seen_set  i32)
    (local $sl_items  i32)
    (local $sorted    i32)
    (local $sn        i32)
    (local $si        i32)
    (local $u_toks    i32)
    (local $locs      i32)
    (local $refs      i32)
    (local $u_keys    i32)
    (local $any_buf   i32)
    (local $uk_b      i32)
    (local $uk_n      i32)
    (local $uk_i      i32)
    (local $bm        i32)
    (local $mods_out  i32)
    (local $sl_set    i32)

    (set $sl_set (call $get_stagel_internal_set))
    (when (i32.eqz $sl_set) (return 0))
    (set $ns_key (call $join_ns_segs $segs_b))
    (set $fp_ids (call $find_filepath_context_nodes $segs_b))
    (when (i32.eqz $fp_ids) (return 0))
    (set $mods_out (call $buf_new 8))
    (set $fn_cnt (call $tok_count $fp_ids))
    (when (i32.eqz $fn_cnt)
      (global.set $ret_i32_b $fp_ids)
      (return $mods_out))

    (set $sl_items (call $buf_new 32))
    (set $seen_set (call $u128_set_new))
    (set $fi 0)
    (block $fdone
      (loop $flp
        (br_if $fdone (i32.ge_u $fi $fn_cnt))
        (set $ctx_id (call $tok_lo $fp_ids $fi))
        (set $in_ctx (call $query_active_triples $DC_IN_CONTEXT_OF 0 (i64.const 0) (i64.const 0) 1 $ctx_id (i64.const 0)))
        (when (i32.eqz $in_ctx) (return 0))
        (set $cn (call $buf_count_i32 $in_ctx))
        (set $ci 0)
        (block $cdone
          (loop $clp
            (br_if $cdone (i32.ge_u $ci $cn))
            (set $ct (call $buf_get_i32 $in_ctx $ci))
            (set $has_a_lo (i64.load offset=8 $ct))
            (set $has_a_hi (i64.load offset=16 $ct))
            (when (call $u128_is_sys_id $has_a_lo $has_a_hi)
              (set $tag (call $query_active_node_raw $has_a_lo))
              (when (i32.eq $tag 2) (return 0))
              (when (i32.eq $tag 1)
                (set $st_tb $ret_i32_a)
                (when
                  (i32.and
                    (i32.eq (call $tok_count $st_tb) 3)
                    (i32.and
                      (i32.eq (call $tok_cp $st_tb 0) $DC_HAS_A)
                      (i32.eq (call $tok_cp $st_tb 2) $DC_PROGRAMMATIC_IDENT)))
                  (set $subj_lo (call $tok_lo $st_tb 1))
                  (set $subj_hi (call $tok_hi $st_tb 1))
                  (set $tag (call $resolve_stage1_decomp $subj_lo $subj_hi))
                  (when (i32.eq $tag 2) (return 0))
                  (when (i32.eq $tag 1)
                    (set $ent_tb $ret_i32_a)
                    (set $ent_st (call $strip_leading_comments $ent_tb))
                    (when
                      (i32.and
                        (i32.gt_u (call $tok_count $ent_st) 0)
                        (i32.and
                          (i32.ne (call $tok_cp $ent_st 0) $DC_BEGIN_MODULE)
                          (i32.ne (call $tok_cp $ent_st 0) $DC_BEGIN_STAGER_MODULE)))
                      (set $ident_b (call $resolve_has_a_value_ascii $has_a_lo))
                      (when (i32.eqz $ident_b) (return 0))
                      (set $ent_tb (call $wrap_routine_value_if_2240 $subj_lo $subj_hi 1 $ident_b $ent_tb)))
                    (set $ent_tb (call $prepend_stagel_internal_if_member $subj_lo $subj_hi $sl_set $ent_tb))
                    (set $unp (call $unpack_stage1_entry_tokens $subj_lo $subj_hi $ent_tb))
                    (when $unp
                      (set $un (call $buf_count_i32 $unp))
                      (set $ui 0)
                      (block $udone
                        (loop $ulp
                          (br_if $udone (i32.ge_u $ui $un))
                          (set $it (call $buf_get_i32 $unp $ui))
                          (when (i32.eqz (call $u128_set_contains $seen_set (i64.load $it) (i64.load offset=8 $it)))
                            (call $u128_set_insert $seen_set (i64.load $it) (i64.load offset=8 $it))
                            (call $buf_push_i32 $sl_items $it))
                          (set $ui (i32.add $ui 1))
                          (br $ulp))))))))
            (set $ci (i32.add $ci 1))
            (br $clp)))
        (set $fi (i32.add $fi 1))
        (br $flp)))

    (set $sorted (call $sort_graph_decl_items $sl_items))
    (set $sn (call $buf_count_i32 $sorted))
    (when (i32.gt_u $sn 0)
      (set $u_toks (call $tok_buf_new 16))
      (set $locs (call $tok_buf_new 16))
      (set $refs (call $tok_buf_new 32))
      (set $u_keys (call $buf_new 16))
      (set $any_buf 0)
      (set $si 0)
      (block $sdone
        (loop $slp
          (br_if $sdone (i32.ge_u $si $sn))
          (set $it (call $buf_get_i32 $sorted $si))
          (set $uk_b (i32.load offset=28 $it))
          (set $uk_n (call $buf_count_i32 $uk_b))
          (set $uk_i 0)
          (block $kdone
            (loop $klp
              (br_if $kdone (i32.ge_u $uk_i $uk_n))
              (call $buf_push_unique_buf $u_keys (call $buf_get_i32 $uk_b $uk_i))
              (set $uk_i (i32.add $uk_i 1))
              (br $klp)))
          (call $tok_extend $u_toks (i32.load offset=32 $it))
          (call $tok_extend $locs (i32.load offset=36 $it))
          (call $tok_extend $refs (i32.load offset=40 $it))
          (when (i32.load offset=20 $it) (set $any_buf 1))
          (set $si (i32.add $si 1))
          (br $slp)))
      (set $bm (call $alloc 64))
      (i32.store $bm 0)
      (i32.store offset=4 $bm 1)
      (i32.store offset=8 $bm $any_buf)
      (i32.store offset=12 $bm 1)
      (i32.store offset=16 $bm 1)
      (i32.store offset=20 $bm $ns_key)
      (i32.store offset=24 $bm $segs_b)
      (i32.store offset=28 $bm $u_keys)
      (i32.store offset=32 $bm (call $extract_top_use_items $u_toks $ns_key))
      (i32.store offset=36 $bm $locs)
      (i32.store offset=40 $bm $refs)
      (i32.store offset=44 $bm $sorted)
      (i32.store offset=48 $bm (call $tok_buf_new 4))
      (call $buf_push_i32 $mods_out $bm))
    (global.set $ret_i32_b $fp_ids)
    (get $mods_out))

  ;; Checks whether raw node `$ctx_lo` starts with `Dc 1963` or `[Dc 511, f229]`
  ;; without expanding or reading any interned string nodes (`-1` error, `0` no, `1` yes).
  (func $is_module_path_ctx_node_raw (param $ctx_lo i64) (result i32)
    (local $tag i32)
    (local $tb  i32)
    (local $n   i32)
    (local $p   i32)
    (local $cp  i32)
    (set $tag (call $query_active_node_raw $ctx_lo))
    (when (i32.eq $tag 2) (return -1))
    (when (i32.ne $tag 1) (return 0))
    (set $tb $ret_i32_a)
    (set $n (call $tok_count $tb))
    (set $p (call $skip_all_comments $tb 0))
    (when (i32.ge_u $p $n) (return 0))
    (set $cp (call $tok_cp $tb $p))
    (when (i32.eq $cp $DC_EM3_MODULE_PATH) (return 1))
    (when
      (i32.and
        (i32.eq $cp $DC_BEGIN_FORMAT_REPR)
        (i32.and
          (i32.lt_u (i32.add $p 1) $n)
          (i32.eq (call $tok_cp $tb (i32.add $p 1)) $FMT_FILEPATH)))
      (return 1))
    (i32.const 0))

  ;; Resolves declaring module context node ID (`Dc 646` on `Dc 574` for `pub` exports,
  ;; or `Dc 598` for private items) without reading `Dc 574` or `Dc 1963` string nodes.
  ;; Returns `0` on error, `1` on success (`$ret_i64_lo = ctx_id`, `$ret_i32_a = is_pub_ctx`).
  (func $resolve_entity_context_id (param $subj_lo i64) (param $subj_hi i64) (result i32)
    (local $props  i32)
    (local $pn     i32)
    (local $pi     i32)
    (local $pe     i32)
    (local $ctxs   i32)
    (local $cn     i32)
    (local $ci     i32)
    (local $ct     i32)
    (local $ctx_lo i64)
    (local $ctx_hi i64)
    (local $chk    i32)
    (set $props (call $query_multi_property $subj_lo $subj_hi $DC_PROGRAMMATIC_IDENT))
    (when (i32.eqz $props) (return 0))
    (set $pn (call $buf_count_i32 $props))
    (set $pi 0)
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $pi $pn))
        (set $pe (call $buf_get_i32 $props $pi))
        (set $ctxs (call $query_active_triples $DC_IN_CONTEXT_OF 1 (i64.load $pe) (i64.const 0) 0 (i64.const 0) (i64.const 0)))
        (when (i32.eqz $ctxs) (return 0))
        (set $cn (call $buf_count_i32 $ctxs))
        (set $ci 0)
        (block $cdone
          (loop $clp
            (br_if $cdone (i32.ge_u $ci $cn))
            (set $ct (call $buf_get_i32 $ctxs $ci))
            (set $ctx_lo (i64.load offset=24 $ct))
            (set $ctx_hi (i64.load offset=32 $ct))
            (when (call $u128_is_sys_id $ctx_lo $ctx_hi)
              (set $chk (call $is_module_path_ctx_node_raw $ctx_lo))
              (when (i32.lt_s $chk 0) (return 0))
              (when (i32.gt_s $chk 0)
                (global.set $ret_i64_lo $ctx_lo)
                (global.set $ret_i32_a 1)
                (return 1)))
            (set $ci (i32.add $ci 1))
            (br $clp)))
        (set $pi (i32.add $pi 1))
        (br $plp)))
    (when (call $u128_is_sys_id $subj_lo $subj_hi)
      (set $ctxs (call $query_active_triples $DC_IS_ASSOCIATED_WITH 1 $subj_lo $subj_hi 0 (i64.const 0) (i64.const 0)))
      (when (i32.eqz $ctxs) (return 0))
      (set $cn (call $buf_count_i32 $ctxs))
      (set $ci 0)
      (block $adone
        (loop $alp
          (br_if $adone (i32.ge_u $ci $cn))
          (set $ct (call $buf_get_i32 $ctxs $ci))
          (set $ctx_lo (i64.load offset=24 $ct))
          (set $ctx_hi (i64.load offset=32 $ct))
          (when (call $u128_is_sys_id $ctx_lo $ctx_hi)
            (set $chk (call $is_module_path_ctx_node_raw $ctx_lo))
            (when (i32.lt_s $chk 0) (return 0))
            (when (i32.gt_s $chk 0)
              (global.set $ret_i64_lo $ctx_lo)
              (global.set $ret_i32_a 0)
              (return 1)))
          (set $ci (i32.add $ci 1))
          (br $alp))))
    (global.set $ret_i64_lo (i64.const 0))
    (global.set $ret_i32_a 0)
    (i32.const 1))

  ;; Resolves declaring namespace segments for `($subj_lo, $subj_hi)` -> `0` absent, `1` found (`$ret_i32_a = segs_b`), `2` err.
  (func $resolve_entity_namespace (param $subj_lo i64) (param $subj_hi i64) (result i32)
    (local $props  i32)
    (local $pn     i32)
    (local $pi     i32)
    (local $pe     i32)
    (local $ctxs   i32)
    (local $cn     i32)
    (local $ci     i32)
    (local $ct     i32)
    (local $ctx_lo i64)
    (local $ctx_hi i64)
    (local $tag    i32)
    (local $pay_tb i32)
    (set $props (call $query_multi_property $subj_lo $subj_hi $DC_PROGRAMMATIC_IDENT))
    (when (i32.eqz $props) (return 2))
    (set $pn (call $buf_count_i32 $props))
    (set $pi 0)
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $pi $pn))
        (set $pe (call $buf_get_i32 $props $pi))
        (set $ctxs (call $query_active_triples $DC_IN_CONTEXT_OF 1 (i64.load $pe) (i64.const 0) 0 (i64.const 0) (i64.const 0)))
        (when (i32.eqz $ctxs) (return 2))
        (set $cn (call $buf_count_i32 $ctxs))
        (set $ci 0)
        (block $cdone
          (loop $clp
            (br_if $cdone (i32.ge_u $ci $cn))
            (set $ct (call $buf_get_i32 $ctxs $ci))
            (set $ctx_lo (i64.load offset=24 $ct))
            (set $ctx_hi (i64.load offset=32 $ct))
            (when (call $u128_is_sys_id $ctx_lo $ctx_hi)
              (set $tag (call $query_active_node_expanded $ctx_lo))
              (when (i32.eq $tag 2) (return 2))
              (when (i32.eq $tag 1)
                (set $pay_tb $ret_i32_a)
                (when (call $read_filepath_segs $pay_tb 0)
                  (when (i32.eq $ret_i32_b (call $tok_count $pay_tb))
                    (return 1)))))
            (set $ci (i32.add $ci 1))
            (br $clp)))
        (set $pi (i32.add $pi 1))
        (br $plp)))
    (i32.const 0))

  ;; Resolves one referenced `($ref_lo, $ref_hi)` directly by Dc ID into synthetic
  ;; `$graph_ctx_l<ctxId>` or `$graph_dc_<sh>` modules without `Dc 574` reads or namespace fan-out.
  ;; Returns `0` error, `2` synthetic mods (`$ret_i32_a = mods_b`).
  (func $resolve_ref_dc_dep (param $ref_lo i64) (param $ref_hi i64) (param $known_set i32) (result i32)
    (local $empty      i32)
    (local $tag        i32)
    (local $ctx_id     i64)
    (local $is_pub_ctx i32)
    (local $has_ctx    i32)
    (local $ent_tb     i32)
    (local $ent_st     i32)
    (local $dep_pub    i32)
    (local $sr_st      i32)
    (local $unp        i32)
    (local $un         i32)
    (local $ui         i32)
    (local $it         i32)
    (local $sname      i32)
    (local $ssegs      i32)
    (local $it_list    i32)
    (local $bm         i32)
    (local $syns       i32)
    (local $sl_set     i32)

    (set $empty (call $buf_new 4))
    (when (call $u128_set_contains $known_set $ref_lo $ref_hi)
      (global.set $ret_i32_a $empty)
      (return 2))
    (set $tag (call $resolve_stage1_decomp $ref_lo $ref_hi))
    (when (i32.eq $tag 2) (return 0))
    (when (i32.ne $tag 1)
      (global.set $ret_i32_a $empty)
      (return 2))
    (set $ent_tb $ret_i32_a)
    (when (i32.eqz (call $resolve_entity_context_id $ref_lo $ref_hi))
      (return 0))
    (set $ctx_id $ret_i64_lo)
    (set $is_pub_ctx $ret_i32_a)
    (set $has_ctx (i64.ne $ctx_id (i64.const 0)))
    (set $ent_st (call $strip_leading_comments $ent_tb))
    (when (i32.and (i32.gt_u (call $tok_count $ent_st) 0) (i32.eq (call $tok_cp $ent_st 0) $DC_BEGIN_ROUTINE))
      (set $dep_pub (i32.or (i32.eqz (call $u128_is_sys_id $ref_lo $ref_hi)) $is_pub_ctx))
      (when (i32.and (i32.eqz $dep_pub) (i32.and (i32.eqz $has_ctx) (call $u128_is_sys_id $ref_lo $ref_hi)))
        (set $tag (call $query_active_node_raw $ref_lo))
        (when (i32.eq $tag 2) (return 0))
        (when (i32.eq $tag 1)
          (set $sr_st (call $strip_leading_comments $ret_i32_a))
          (when (i32.and (i32.gt_u (call $tok_count $sr_st) 0) (i32.eq (call $tok_cp $sr_st 0) $DC_BEGIN_ROUTINE))
            (set $dep_pub 1))))
      (set $ent_tb (call $wrap_routine_value_if_2240 $ref_lo $ref_hi $dep_pub 0 $ent_tb)))
    (when (i32.and (i32.gt_u (call $tok_count $ent_st) 0) (i32.ne (call $tok_cp $ent_st 0) $DC_BEGIN_ROUTINE))
      (set $ent_tb (call $wrap_routine_value_if_2240 $ref_lo $ref_hi 0 0 $ent_tb)))
    (set $sl_set (call $get_stagel_internal_set))
    (when (i32.eqz $sl_set) (return 0))
    (set $ent_tb (call $prepend_stagel_internal_if_member $ref_lo $ref_hi $sl_set $ent_tb))
    (set $unp (call $unpack_stage1_entry_tokens $ref_lo $ref_hi $ent_tb))
    (when (i32.eqz $unp)
      (global.set $ret_i32_a $empty)
      (return 2))
    (set $un (call $buf_count_i32 $unp))
    (set $syns (call $buf_new (i32.add (i32.shl $un 2) 4)))
    (set $sname (call $buf_new 32))
    (call $buf_push_u8 $sname 36)  ;; '$'
    (call $buf_push_u8 $sname 103) ;; 'g'
    (call $buf_push_u8 $sname 114) ;; 'r'
    (call $buf_push_u8 $sname 97)  ;; 'a'
    (call $buf_push_u8 $sname 112) ;; 'p'
    (call $buf_push_u8 $sname 104) ;; 'h'
    (call $buf_push_u8 $sname 95)  ;; '_'
    (if $has_ctx
      (then
        (call $buf_push_u8 $sname 99)  ;; 'c'
        (call $buf_push_u8 $sname 116) ;; 't'
        (call $buf_push_u8 $sname 120) ;; 'x'
        (call $buf_push_u8 $sname 95)  ;; '_'
        (call $buf_push_dc_shorthand $sname $ctx_id (i64.const 0)))
      (else
        (call $buf_push_u8 $sname 100) ;; 'd'
        (call $buf_push_u8 $sname 99)  ;; 'c'
        (call $buf_push_u8 $sname 95)  ;; '_'
        (call $buf_push_dc_shorthand $sname $ref_lo $ref_hi)))
    (set $ssegs (call $buf_new 8))
    (call $buf_push_i32 $ssegs $sname)
    (set $ui 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $ui $un))
        (set $it (call $buf_get_i32 $unp $ui))
        (set $it_list (call $buf_new 8))
        (call $buf_push_i32 $it_list $it)
        (set $bm (call $alloc 64))
        (i32.store $bm 0)
        (i32.store offset=4 $bm (i32.load offset=16 $it))
        (i32.store offset=8 $bm (i32.load offset=20 $it))
        (i32.store offset=12 $bm $has_ctx)
        (i32.store offset=16 $bm (i32.or $has_ctx (i32.load offset=16 $it)))
        (i32.store offset=20 $bm $sname)
        (i32.store offset=24 $bm $ssegs)
        (i32.store offset=28 $bm (i32.load offset=28 $it))
        (i32.store offset=32 $bm (i32.load offset=32 $it))
        (i32.store offset=36 $bm (i32.load offset=36 $it))
        (i32.store offset=40 $bm (i32.load offset=40 $it))
        (i32.store offset=44 $bm $it_list)
        (i32.store offset=48 $bm (call $tok_buf_new 4))
        (i64.store offset=56 $bm $ctx_id)
        (call $buf_push_i32 $syns $bm)
        (set $ui (i32.add $ui 1))
        (br $lp)))
    (global.set $ret_i32_a $syns)
    (i32.const 2))

  ;; Coalesces `$dep_mods` entries sharing `(is_real_ns == 1, ns_key)` (remapping `$graph_ctx_l<ctxId>`
  ;; to explicit `use` namespace keys when present in `$ctx_ns_list`) and deduplicates items by `subj_id`.
  (func $coalesce_same_ns_dep_mods (param $dep_mods i32) (param $ctx_ns_list i32) (result i32)
    (local $n         i32)
    (local $cn_cnt    i32)
    (local $i         i32)
    (local $j         i32)
    (local $m         i32)
    (local $mj        i32)
    (local $ce        i32)
    (local $ctx_id    i64)
    (local $used      i32)
    (local $out       i32)
    (local $grp       i32)
    (local $gn        i32)
    (local $gi        i32)
    (local $mg        i32)
    (local $seen_ids  i32)
    (local $raw_items i32)
    (local $ib        i32)
    (local $in_cnt    i32)
    (local $ii        i32)
    (local $it        i32)
    (local $sorted    i32)
    (local $sn        i32)
    (local $si        i32)
    (local $u_toks    i32)
    (local $locs      i32)
    (local $refs      i32)
    (local $u_keys    i32)
    (local $any_buf   i32)
    (local $uk_b      i32)
    (local $uk_n      i32)
    (local $uk_i      i32)
    (local $bm        i32)

    (set $n (call $buf_count_i32 $dep_mods))
    (when (i32.le_u $n 1) (return $dep_mods))
    (set $cn_cnt (call $buf_count_i32 $ctx_ns_list))
    (when (i32.gt_u $cn_cnt 0)
      (set $i 0)
      (block $rm_done
        (loop $rm_lp
          (br_if $rm_done (i32.ge_u $i $n))
          (set $m (call $buf_get_i32 $dep_mods $i))
          (set $ctx_id (i64.load offset=56 $m))
          (when (i32.and (i32.load offset=12 $m) (i64.ne $ctx_id (i64.const 0)))
            (set $j 0)
            (block $ce_done
              (loop $ce_lp
                (br_if $ce_done (i32.ge_u $j $cn_cnt))
                (set $ce (call $buf_get_i32 $ctx_ns_list $j))
                (when (i64.eq (i64.load $ce) $ctx_id)
                  (i32.store offset=20 $m (i32.load offset=8 $ce))
                  (i32.store offset=24 $m (i32.load offset=12 $ce))
                  (i64.store offset=56 $m (i64.const 0))
                  (br $ce_done))
                (set $j (i32.add $j 1))
                (br $ce_lp))))
          (set $i (i32.add $i 1))
          (br $rm_lp))))

    (set $used (call $alloc (i32.add $n 8)))
    (set $out (call $buf_new (i32.shl $n 2)))
    (set $i 0)
    (block $odone
      (loop $olp
        (br_if $odone (i32.ge_u $i $n))
        (when (i32.eqz (i32.load8_u (i32.add $used $i)))
          (set $m (call $buf_get_i32 $dep_mods $i))
          (if (i32.eqz (i32.load offset=12 $m))
            (then (call $buf_push_i32 $out $m))
            (else
              (set $grp (call $buf_new 32))
              (set $j $i)
              (block $gdone
                (loop $glp
                  (br_if $gdone (i32.ge_u $j $n))
                  (when (i32.eqz (i32.load8_u (i32.add $used $j)))
                    (set $mj (call $buf_get_i32 $dep_mods $j))
                    (when
                      (i32.and
                        (i32.load offset=12 $mj)
                        (call $buf_eq (i32.load offset=20 $mj) (i32.load offset=20 $m)))
                      (i32.store8 (i32.add $used $j) 1)
                      (call $buf_push_i32 $grp $j)))
                  (set $j (i32.add $j 1))
                  (br $glp)))
              (set $gn (call $buf_count_i32 $grp))
              (if (i32.le_u $gn 1)
                (then (call $buf_push_i32 $out $m))
                (else
                  (set $seen_ids (call $u128_set_new))
                  (set $raw_items (call $buf_new (i32.shl $gn 2)))
                  (set $gi 0)
                  (block $p1done
                    (loop $p1lp
                      (br_if $p1done (i32.ge_u $gi $gn))
                      (set $mg (call $buf_get_i32 $dep_mods (call $buf_get_i32 $grp $gi)))
                      (when (i64.eqz (i64.load offset=56 $mg))
                        (set $ib (i32.load offset=44 $mg))
                        (set $in_cnt (call $buf_count_i32 $ib))
                        (set $ii 0)
                        (block $i1done
                          (loop $i1lp
                            (br_if $i1done (i32.ge_u $ii $in_cnt))
                            (set $it (call $buf_get_i32 $ib $ii))
                            (when (i32.eqz (call $u128_set_contains $seen_ids (i64.load $it) (i64.load offset=8 $it)))
                              (call $u128_set_insert $seen_ids (i64.load $it) (i64.load offset=8 $it))
                              (call $buf_push_i32 $raw_items $it))
                            (set $ii (i32.add $ii 1))
                            (br $i1lp))))
                      (set $gi (i32.add $gi 1))
                      (br $p1lp)))
                  (set $gi 0)
                  (block $p2done
                    (loop $p2lp
                      (br_if $p2done (i32.ge_u $gi $gn))
                      (set $mg (call $buf_get_i32 $dep_mods (call $buf_get_i32 $grp $gi)))
                      (when (i64.ne (i64.load offset=56 $mg) (i64.const 0))
                        (set $ib (i32.load offset=44 $mg))
                        (set $in_cnt (call $buf_count_i32 $ib))
                        (set $ii 0)
                        (block $i2done
                          (loop $i2lp
                            (br_if $i2done (i32.ge_u $ii $in_cnt))
                            (set $it (call $buf_get_i32 $ib $ii))
                            (when (i32.eqz (call $u128_set_contains $seen_ids (i64.load $it) (i64.load offset=8 $it)))
                              (call $u128_set_insert $seen_ids (i64.load $it) (i64.load offset=8 $it))
                              (call $buf_push_i32 $raw_items $it))
                            (set $ii (i32.add $ii 1))
                            (br $i2lp))))
                      (set $gi (i32.add $gi 1))
                      (br $p2lp)))
                  (set $sorted (call $sort_graph_decl_items $raw_items))
                  (set $sn (call $buf_count_i32 $sorted))
                  (set $u_toks (call $tok_buf_new 16))
                  (set $locs (call $tok_buf_new 16))
                  (set $refs (call $tok_buf_new 32))
                  (set $u_keys (call $buf_new 16))
                  (set $any_buf 0)
                  (set $si 0)
                  (block $bsdone
                    (loop $bslp
                      (br_if $bsdone (i32.ge_u $si $sn))
                      (set $it (call $buf_get_i32 $sorted $si))
                      (set $uk_b (i32.load offset=28 $it))
                      (set $uk_n (call $buf_count_i32 $uk_b))
                      (set $uk_i 0)
                      (block $kdone
                        (loop $klp
                          (br_if $kdone (i32.ge_u $uk_i $uk_n))
                          (call $buf_push_unique_buf $u_keys (call $buf_get_i32 $uk_b $uk_i))
                          (set $uk_i (i32.add $uk_i 1))
                          (br $klp)))
                      (call $tok_extend $u_toks (i32.load offset=32 $it))
                      (call $tok_extend $locs (i32.load offset=36 $it))
                      (call $tok_extend $refs (i32.load offset=40 $it))
                      (when (i32.load offset=20 $it) (set $any_buf 1))
                      (set $si (i32.add $si 1))
                      (br $bslp)))
                  (set $bm (call $alloc 64))
                  (i32.store $bm 0)
                  (i32.store offset=4 $bm 1)
                  (i32.store offset=8 $bm $any_buf)
                  (i32.store offset=12 $bm 1)
                  (i32.store offset=16 $bm 1)
                  (i32.store offset=20 $bm (i32.load offset=20 $m))
                  (i32.store offset=24 $bm (i32.load offset=24 $m))
                  (i32.store offset=28 $bm $u_keys)
                  (i32.store offset=32 $bm (call $extract_top_use_items $u_toks (i32.load offset=20 $m)))
                  (i32.store offset=36 $bm $locs)
                  (i32.store offset=40 $bm $refs)
                  (i32.store offset=44 $bm $sorted)
                  (i32.store offset=48 $bm (call $tok_buf_new 4))
                  (call $buf_push_i32 $out $bm))))))
        (set $i (i32.add $i 1))
        (br $olp)))
    (get $out))

  ;; Collects transitive Stage 1 namespace and synthetic Dc dependencies for `$caller_mods`.
  ;; Returns `$dep_mods_b` (`0` on error), setting `$ret_i32_b = caller_local_set`.
  (func $collect_transitive_dep_mods (param $caller_mods i32) (result i32)
    (local $dep_mods   i32)
    (local $loaded_ns  i32)
    (local $enq_ns     i32)
    (local $ns_queue   i32)
    (local $dc_queue   i32)
    (local $enq_dc_set i32)
    (local $known_set  i32)
    (local $caller_set i32)
    (local $cm_cnt     i32)
    (local $ci         i32)
    (local $cm         i32)
    (local $tb         i32)
    (local $tn         i32)
    (local $ti         i32)
    (local $ub         i32)
    (local $un         i32)
    (local $ui         i32)
    (local $uk         i32)
    (local $lo         i64)
    (local $hi         i64)
    (local $ns_idx     i32)
    (local $dc_idx     i32)
    (local $ns_key     i32)
    (local $lnr        i32)
    (local $ln         i32)
    (local $li         i32)
    (local $dm         i32)
    (local $shadowed   i32)
    (local $si         i32)
    (local $sr         i32)
    (local $ctx_ns_b   i32)
    (local $ns_segs_b  i32)
    (local $fp_ids     i32)
    (local $ce         i32)

    (set $dep_mods (call $buf_new 64))
    (set $ctx_ns_b (call $buf_new 32))
    (set $loaded_ns (call $buf_new 32))
    (set $enq_ns (call $buf_new 32))
    (set $ns_queue (call $buf_new 32))
    (set $dc_queue (call $tok_buf_new 32))
    (set $enq_dc_set (call $u128_set_new))
    (set $known_set (call $u128_set_new))
    (set $caller_set (call $u128_set_new))

    (set $cm_cnt (call $buf_count_i32 $caller_mods))
    (set $ci 0)
    (block $cdone
      (loop $clp
        (br_if $cdone (i32.ge_u $ci $cm_cnt))
        (set $cm (call $buf_get_i32 $caller_mods $ci))
        (set $tb (i32.load offset=36 $cm))
        (set $tn (call $tok_count $tb))
        (set $ti 0)
        (block $ldone
          (loop $llp
            (br_if $ldone (i32.ge_u $ti $tn))
            (call $u128_set_insert $known_set (call $tok_lo $tb $ti) (call $tok_hi $tb $ti))
            (call $u128_set_insert $caller_set (call $tok_lo $tb $ti) (call $tok_hi $tb $ti))
            (set $ti (i32.add $ti 1))
            (br $llp)))
        (set $ub (i32.load offset=28 $cm))
        (set $un (call $buf_count_i32 $ub))
        (set $ui 0)
        (block $udone
          (loop $ulp
            (br_if $udone (i32.ge_u $ui $un))
            (set $uk (call $buf_get_i32 $ub $ui))
            (when (i32.eqz (call $buf_contains_buf $enq_ns $uk))
              (call $buf_push_i32 $enq_ns $uk)
              (call $buf_push_i32 $ns_queue $uk))
            (set $ui (i32.add $ui 1))
            (br $ulp)))
        (set $tb (i32.load offset=40 $cm))
        (set $tn (call $tok_count $tb))
        (set $ti 0)
        (block $rdone
          (loop $rlp
            (br_if $rdone (i32.ge_u $ti $tn))
            (set $lo (call $tok_lo $tb $ti))
            (set $hi (call $tok_hi $tb $ti))
            (when (i32.eqz (call $u128_set_contains $enq_dc_set $lo $hi))
              (call $u128_set_insert $enq_dc_set $lo $hi)
              (call $tok_push $dc_queue $lo $hi))
            (set $ti (i32.add $ti 1))
            (br $rlp)))
        (set $ci (i32.add $ci 1))
        (br $clp)))

    (set $ns_idx 0)
    (set $dc_idx 0)
    (block $wdone
      (loop $wlp
        (br_if $wdone
          (i32.and
            (i32.ge_u $ns_idx (call $buf_count_i32 $ns_queue))
            (i32.ge_u $dc_idx (call $tok_count $dc_queue))))

        (block $ndone
          (loop $nlp
            (br_if $ndone (i32.ge_u $ns_idx (call $buf_count_i32 $ns_queue)))
            (set $ns_key (call $buf_get_i32 $ns_queue $ns_idx))
            (set $ns_idx (i32.add $ns_idx 1))
            (when (i32.eqz (call $buf_contains_buf $loaded_ns $ns_key))
              (call $buf_push_i32 $loaded_ns $ns_key)
              (set $ns_segs_b (call $split_ns_key $ns_key))
              (set $lnr (call $load_stage1_namespace_modules $ns_segs_b))
              (when (i32.eqz $lnr) (return 0))
              (set $fp_ids $ret_i32_b)
              (set $ln (call $buf_count_i32 $lnr))
              (set $li 0)
              (block $mdone
                (loop $mlp
                  (br_if $mdone (i32.ge_u $li $ln))
                  (set $dm (call $buf_get_i32 $lnr $li))
                  (set $shadowed 0)
                  (set $si 0)
                  (block $sdone
                    (loop $slp
                      (br_if $sdone (i32.ge_u $si $cm_cnt))
                      (when (call $buf_eq (i32.load offset=20 (call $buf_get_i32 $caller_mods $si)) (i32.load offset=20 $dm))
                        (set $shadowed 1)
                        (br $sdone))
                      (set $si (i32.add $si 1))
                      (br $slp)))
                  (when (i32.eqz $shadowed)
                    (set $tn (call $tok_count $fp_ids))
                    (set $ti 0)
                    (block $cfdone
                      (loop $cflp
                        (br_if $cfdone (i32.ge_u $ti $tn))
                        (set $ce (call $alloc 16))
                        (i64.store $ce (call $tok_lo $fp_ids $ti))
                        (i32.store offset=8 $ce $ns_key)
                        (i32.store offset=12 $ce $ns_segs_b)
                        (call $buf_push_i32 $ctx_ns_b $ce)
                        (set $ti (i32.add $ti 1))
                        (br $cflp)))
                    (call $buf_push_i32 $dep_mods $dm)
                    (set $tb (i32.load offset=36 $dm))
                    (set $tn (call $tok_count $tb))
                    (set $ti 0)
                    (block $dl1
                      (loop $dll1
                        (br_if $dl1 (i32.ge_u $ti $tn))
                        (call $u128_set_insert $known_set (call $tok_lo $tb $ti) (call $tok_hi $tb $ti))
                        (set $ti (i32.add $ti 1))
                        (br $dll1)))
                    (set $ub (i32.load offset=28 $dm))
                    (set $un (call $buf_count_i32 $ub))
                    (set $ui 0)
                    (block $du1
                      (loop $dul1
                        (br_if $du1 (i32.ge_u $ui $un))
                        (set $uk (call $buf_get_i32 $ub $ui))
                        (when (i32.eqz (call $buf_contains_buf $enq_ns $uk))
                          (call $buf_push_i32 $enq_ns $uk)
                          (call $buf_push_i32 $ns_queue $uk))
                        (set $ui (i32.add $ui 1))
                        (br $dul1)))
                    (set $tb (i32.load offset=40 $dm))
                    (set $tn (call $tok_count $tb))
                    (set $ti 0)
                    (block $dr1
                      (loop $drl1
                        (br_if $dr1 (i32.ge_u $ti $tn))
                        (set $lo (call $tok_lo $tb $ti))
                        (set $hi (call $tok_hi $tb $ti))
                        (when (i32.eqz (call $u128_set_contains $enq_dc_set $lo $hi))
                          (call $u128_set_insert $enq_dc_set $lo $hi)
                          (call $tok_push $dc_queue $lo $hi))
                        (set $ti (i32.add $ti 1))
                        (br $drl1))))
                  (set $li (i32.add $li 1))
                  (br $mlp))))
            (br $nlp)))

        (when (i32.lt_u $dc_idx (call $tok_count $dc_queue))
          (set $lo (call $tok_lo $dc_queue $dc_idx))
          (set $hi (call $tok_hi $dc_queue $dc_idx))
          (set $dc_idx (i32.add $dc_idx 1))
          (set $sr (call $resolve_ref_dc_dep $lo $hi $known_set))
          (when (i32.eqz $sr) (return 0))
          (if (i32.eq $sr 1)
            (then
              (set $uk $ret_i32_a)
              (when (i32.eqz (call $buf_contains_buf $enq_ns $uk))
                (call $buf_push_i32 $enq_ns $uk)
                (call $buf_push_i32 $ns_queue $uk)))
            (else
              (set $lnr $ret_i32_a)
              (set $ln (call $buf_count_i32 $lnr))
              (set $li 0)
              (block $ydone
                (loop $ylp
                  (br_if $ydone (i32.ge_u $li $ln))
                  (set $dm (call $buf_get_i32 $lnr $li))
                  (call $buf_push_i32 $dep_mods $dm)
                  (set $tb (i32.load offset=36 $dm))
                  (set $tn (call $tok_count $tb))
                  (set $ti 0)
                  (block $yl1
                    (loop $yll1
                      (br_if $yl1 (i32.ge_u $ti $tn))
                      (call $u128_set_insert $known_set (call $tok_lo $tb $ti) (call $tok_hi $tb $ti))
                      (set $ti (i32.add $ti 1))
                      (br $yll1)))
                  (set $ub (i32.load offset=28 $dm))
                  (set $un (call $buf_count_i32 $ub))
                  (set $ui 0)
                  (block $yu1
                    (loop $yul1
                      (br_if $yu1 (i32.ge_u $ui $un))
                      (set $uk (call $buf_get_i32 $ub $ui))
                      (when (i32.eqz (call $buf_contains_buf $enq_ns $uk))
                        (call $buf_push_i32 $enq_ns $uk)
                        (call $buf_push_i32 $ns_queue $uk))
                      (set $ui (i32.add $ui 1))
                      (br $yul1)))
                  (set $tb (i32.load offset=40 $dm))
                  (set $tn (call $tok_count $tb))
                  (set $ti 0)
                  (block $yr1
                    (loop $yrl1
                      (br_if $yr1 (i32.ge_u $ti $tn))
                      (set $lo (call $tok_lo $tb $ti))
                      (set $hi (call $tok_hi $tb $ti))
                      (when (i32.eqz (call $u128_set_contains $enq_dc_set $lo $hi))
                        (call $u128_set_insert $enq_dc_set $lo $hi)
                        (call $tok_push $dc_queue $lo $hi))
                      (set $ti (i32.add $ti 1))
                      (br $yrl1)))
                  (set $li (i32.add $li 1))
                  (br $ylp))))))
        (br $wlp)))

    (set $dep_mods (call $coalesce_same_ns_dep_mods $dep_mods $ctx_ns_b))
    (global.set $ret_i32_b $caller_set)
    (get $dep_mods))

  ;; Builds inter-module dependency adjacency list (`$buf` of `$buf` of `i32` indices) for `$mods_b`.
  (func $build_mod_dep_adj (param $mods_b i32) (result i32)
    (local $n        i32)
    (local $owners   i32)
    (local $bi       i32)
    (local $mi       i32)
    (local $m        i32)
    (local $locs     i32)
    (local $ln       i32)
    (local $li       i32)
    (local $lo       i64)
    (local $hi       i64)
    (local $ow       i32)
    (local $adj      i32)
    (local $i        i32)
    (local $j        i32)
    (local $mod_i    i32)
    (local $mod_j    i32)
    (local $has_edge i32)
    (local $edges    i32)
    (local $refs     i32)
    (local $rn       i32)
    (local $ri       i32)
    (local $bucket   i32)
    (local $bn       i32)
    (local $is_loc   i32)

    (set $n (call $buf_count_i32 $mods_b))
    (set $owners (call $alloc 256))
    (set $bi 0)
    (block $bdone
      (loop $blp
        (br_if $bdone (i32.ge_u $bi 64))
        (i32.store (i32.add $owners (i32.shl $bi 2)) (call $buf_new 16))
        (set $bi (i32.add $bi 1))
        (br $blp)))

    (set $mi 0)
    (block $mdone
      (loop $mlp
        (br_if $mdone (i32.ge_u $mi $n))
        (set $m (call $buf_get_i32 $mods_b $mi))
        (set $locs (i32.load offset=36 $m))
        (set $ln (call $tok_count $locs))
        (set $li 0)
        (block $ldone
          (loop $llp
            (br_if $ldone (i32.ge_u $li $ln))
            (set $lo (call $tok_lo $locs $li))
            (set $hi (call $tok_hi $locs $li))
            (set $ow (call $alloc 24))
            (i64.store $ow $lo)
            (i64.store offset=8 $ow $hi)
            (i32.store offset=16 $ow $mi)
            (call $buf_push_i32
              (i32.load (i32.add $owners (i32.shl (call $u128_bucket_idx $lo $hi) 2)))
              $ow)
            (set $li (i32.add $li 1))
            (br $llp)))
        (set $mi (i32.add $mi 1))
        (br $mlp)))

    (set $adj (call $buf_new (i32.add (i32.shl $n 2) 4)))
    (set $i 0)
    (block $idone
      (loop $ilp
        (br_if $idone (i32.ge_u $i $n))
        (set $mod_i (call $buf_get_i32 $mods_b $i))
        (set $has_edge (call $alloc (i32.add $n 8)))
        (set $edges (call $buf_new 16))
        (when (i32.gt_u (call $buf_count_i32 (i32.load offset=28 $mod_i)) 0)
          (set $j 0)
          (block $jdone
            (loop $jlp
              (br_if $jdone (i32.ge_u $j $n))
              (when (i32.ne $i $j)
                (set $mod_j (call $buf_get_i32 $mods_b $j))
                (when (call $buf_contains_buf (i32.load offset=28 $mod_i) (i32.load offset=20 $mod_j))
                  (when (i32.eqz (i32.load8_u (i32.add $has_edge $j)))
                    (i32.store8 (i32.add $has_edge $j) 1)
                    (call $buf_push_i32 $edges $j))))
              (set $j (i32.add $j 1))
              (br $jlp))))

        (set $refs (i32.load offset=40 $mod_i))
        (set $rn (call $tok_count $refs))
        (set $ri 0)
        (block $rdone
          (loop $rlp
            (br_if $rdone (i32.ge_u $ri $rn))
            (set $lo (call $tok_lo $refs $ri))
            (set $hi (call $tok_hi $refs $ri))
            (set $bucket (i32.load (i32.add $owners (i32.shl (call $u128_bucket_idx $lo $hi) 2))))
            (set $bn (call $buf_count_i32 $bucket))
            (set $is_loc 0)
            (set $bi 0)
            (block $o1done
              (loop $o1lp
                (br_if $o1done (i32.ge_u $bi $bn))
                (set $ow (call $buf_get_i32 $bucket $bi))
                (when
                  (i32.and
                    (i32.eq (i32.load offset=16 $ow) $i)
                    (call $u128_eq (i64.load $ow) (i64.load offset=8 $ow) $lo $hi))
                  (set $is_loc 1)
                  (br $o1done))
                (set $bi (i32.add $bi 1))
                (br $o1lp)))
            (when (i32.eqz $is_loc)
              (set $bi 0)
              (block $o2done
                (loop $o2lp
                  (br_if $o2done (i32.ge_u $bi $bn))
                  (set $ow (call $buf_get_i32 $bucket $bi))
                  (when (call $u128_eq (i64.load $ow) (i64.load offset=8 $ow) $lo $hi)
                    (set $j (i32.load offset=16 $ow))
                    (when (i32.eqz (i32.load8_u (i32.add $has_edge $j)))
                      (i32.store8 (i32.add $has_edge $j) 1)
                      (call $buf_push_i32 $edges $j)))
                  (set $bi (i32.add $bi 1))
                  (br $o2lp))))
            (set $ri (i32.add $ri 1))
            (br $rlp)))

        (call $buf_push_i32 $adj $edges)
        (set $i (i32.add $i 1))
        (br $ilp)))
    (get $adj))

  (func $merge_bundled_mod_group (param $base i32) (param $extras_b i32) (result i32)
    (local $items_b   i32)
    (local $u_keys    i32)
    (local $u_toks    i32)
    (local $loc_buf   i32)
    (local $loc_set   i32)
    (local $ref_buf   i32)
    (local $ref_set   i32)
    (local $has_buf   i32)
    (local $tb        i32)
    (local $tn        i32)
    (local $ti        i32)
    (local $ub        i32)
    (local $un        i32)
    (local $ui        i32)
    (local $en        i32)
    (local $ei        i32)
    (local $ex        i32)
    (local $lo        i64)
    (local $hi        i64)
    (local $bm        i32)

    (set $items_b (call $buf_new 32))
    (call $buf_push_bytes $items_b (i32.load (i32.load offset=44 $base)) (i32.load offset=4 (i32.load offset=44 $base)))
    (set $u_keys (call $buf_new 16))
    (call $buf_push_bytes $u_keys (i32.load (i32.load offset=28 $base)) (i32.load offset=4 (i32.load offset=28 $base)))
    (set $u_toks (call $tok_buf_new 16))
    (call $tok_extend $u_toks (i32.load offset=32 $base))
    (set $loc_buf (call $tok_buf_new 16))
    (set $loc_set (call $u128_set_new))
    (set $tb (i32.load offset=36 $base))
    (set $tn (call $tok_count $tb))
    (set $ti 0)
    (block $l0done
      (loop $l0lp
        (br_if $l0done (i32.ge_u $ti $tn))
        (set $lo (call $tok_lo $tb $ti))
        (set $hi (call $tok_hi $tb $ti))
        (call $u128_set_insert $loc_set $lo $hi)
        (call $tok_push $loc_buf $lo $hi)
        (set $ti (i32.add $ti 1))
        (br $l0lp)))

    (set $ref_buf (call $tok_buf_new 32))
    (set $ref_set (call $u128_set_new))
    (set $tb (i32.load offset=40 $base))
    (set $tn (call $tok_count $tb))
    (set $ti 0)
    (block $r0done
      (loop $r0lp
        (br_if $r0done (i32.ge_u $ti $tn))
        (set $lo (call $tok_lo $tb $ti))
        (set $hi (call $tok_hi $tb $ti))
        (call $u128_set_insert $ref_set $lo $hi)
        (call $tok_push $ref_buf $lo $hi)
        (set $ti (i32.add $ti 1))
        (br $r0lp)))

    (set $has_buf (i32.load offset=8 $base))
    (set $en (call $buf_count_i32 $extras_b))
    (set $ei 0)
    (block $edone
      (loop $elp
        (br_if $edone (i32.ge_u $ei $en))
        (set $ex (call $buf_get_i32 $extras_b $ei))
        (when (i32.load offset=8 $ex) (set $has_buf 1))
        (call $buf_push_bytes $items_b (i32.load (i32.load offset=44 $ex)) (i32.load offset=4 (i32.load offset=44 $ex)))
        (set $ub (i32.load offset=28 $ex))
        (set $un (call $buf_count_i32 $ub))
        (set $ui 0)
        (block $udone
          (loop $ulp
            (br_if $udone (i32.ge_u $ui $un))
            (call $buf_push_unique_buf $u_keys (call $buf_get_i32 $ub $ui))
            (set $ui (i32.add $ui 1))
            (br $ulp)))
        (call $tok_extend $u_toks (i32.load offset=32 $ex))
        (set $tb (i32.load offset=36 $ex))
        (set $tn (call $tok_count $tb))
        (set $ti 0)
        (block $l1done
          (loop $l1lp
            (br_if $l1done (i32.ge_u $ti $tn))
            (set $lo (call $tok_lo $tb $ti))
            (set $hi (call $tok_hi $tb $ti))
            (when (i32.eqz (call $u128_set_contains $loc_set $lo $hi))
              (call $u128_set_insert $loc_set $lo $hi)
              (call $tok_push $loc_buf $lo $hi))
            (set $ti (i32.add $ti 1))
            (br $l1lp)))
        (set $tb (i32.load offset=40 $ex))
        (set $tn (call $tok_count $tb))
        (set $ti 0)
        (block $r1done
          (loop $r1lp
            (br_if $r1done (i32.ge_u $ti $tn))
            (set $lo (call $tok_lo $tb $ti))
            (set $hi (call $tok_hi $tb $ti))
            (when (i32.eqz (call $u128_set_contains $ref_set $lo $hi))
              (call $u128_set_insert $ref_set $lo $hi)
              (call $tok_push $ref_buf $lo $hi))
            (set $ti (i32.add $ti 1))
            (br $r1lp)))
        (set $ei (i32.add $ei 1))
        (br $elp)))

    (set $bm (call $alloc 64))
    (i32.store $bm (i32.load $base))
    (i32.store offset=4 $bm (i32.load offset=4 $base))
    (i32.store offset=8 $bm $has_buf)
    (i32.store offset=12 $bm (i32.load offset=12 $base))
    (i32.store offset=16 $bm (i32.load offset=16 $base))
    (i32.store offset=20 $bm (i32.load offset=20 $base))
    (i32.store offset=24 $bm (i32.load offset=24 $base))
    (i32.store offset=28 $bm $u_keys)
    (i32.store offset=32 $bm $u_toks)
    (i32.store offset=36 $bm $loc_buf)
    (i32.store offset=40 $bm $ref_buf)
    (i32.store offset=44 $bm $items_b)
    (i32.store offset=48 $bm (call $tok_buf_new 4))
    (get $bm))

  ;; Phase 1: Absorbs private `$graph_dc_*` helpers belonging to a unique anchor module.
  (func $absorb_private_graph_helpers (param $caller_mods i32) (param $caller_set i32) (param $dep_list i32) (result i32)
    (local $nd         i32)
    (local $p1_adj     i32)
    (local $reached    i32)
    (local $rc_q       i32)
    (local $cm_cnt     i32)
    (local $ci         i32)
    (local $refs       i32)
    (local $rn         i32)
    (local $ri         i32)
    (local $lo         i64)
    (local $hi         i64)
    (local $j          i32)
    (local $dj         i32)
    (local $rci        i32)
    (local $ru         i32)
    (local $nbs        i32)
    (local $nn         i32)
    (local $ni         i32)
    (local $nv         i32)
    (local $owner_cnt  i32)
    (local $sole_owner i32)
    (local $ai         i32)
    (local $h_seen     i32)
    (local $hq         i32)
    (local $hqi        i32)
    (local $hu         i32)
    (local $oc         i32)
    (local $absorbed   i32)
    (local $removed    i32)
    (local $hi_idx     i32)
    (local $post_mods  i32)
    (local $pa         i32)
    (local $ph         i32)
    (local $extras     i32)

    (set $nd (call $buf_count_i32 $dep_list))
    (when (i32.eqz $nd) (return $dep_list))
    (set $p1_adj (call $build_mod_dep_adj $dep_list))
    (set $reached (call $alloc (i32.add $nd 8)))
    (set $rc_q (call $buf_new (i32.shl $nd 2)))

    (set $cm_cnt (call $buf_count_i32 $caller_mods))
    (set $ci 0)
    (block $cdone
      (loop $clp
        (br_if $cdone (i32.ge_u $ci $cm_cnt))
        (set $refs (i32.load offset=40 (call $buf_get_i32 $caller_mods $ci)))
        (set $rn (call $tok_count $refs))
        (set $ri 0)
        (block $rdone
          (loop $rlp
            (br_if $rdone (i32.ge_u $ri $rn))
            (set $lo (call $tok_lo $refs $ri))
            (set $hi (call $tok_hi $refs $ri))
            (when (i32.eqz (call $u128_set_contains $caller_set $lo $hi))
              (set $j 0)
              (block $jdone
                (loop $jlp
                  (br_if $jdone (i32.ge_u $j $nd))
                  (set $dj (call $buf_get_i32 $dep_list $j))
                  (when
                    (i32.and
                      (i32.eqz (i32.load offset=16 $dj))
                      (call $tok_list_contains (i32.load offset=36 $dj) $lo $hi))
                    (when (i32.eqz (i32.load8_u (i32.add $reached $j)))
                      (i32.store8 (i32.add $reached $j) 1)
                      (call $buf_push_i32 $rc_q $j)))
                  (set $j (i32.add $j 1))
                  (br $jlp))))
            (set $ri (i32.add $ri 1))
            (br $rlp)))
        (set $ci (i32.add $ci 1))
        (br $clp)))

    (set $rci 0)
    (block $q1done
      (loop $q1lp
        (br_if $q1done (i32.ge_u $rci (call $buf_count_i32 $rc_q)))
        (set $ru (call $buf_get_i32 $rc_q $rci))
        (set $rci (i32.add $rci 1))
        (set $nbs (call $buf_get_i32 $p1_adj $ru))
        (set $nn (call $buf_count_i32 $nbs))
        (set $ni 0)
        (block $n1done
          (loop $n1lp
            (br_if $n1done (i32.ge_u $ni $nn))
            (set $nv (call $buf_get_i32 $nbs $ni))
            (when
              (i32.and
                (i32.eqz (i32.load offset=16 (call $buf_get_i32 $dep_list $nv)))
                (i32.eqz (i32.load8_u (i32.add $reached $nv))))
              (i32.store8 (i32.add $reached $nv) 1)
              (call $buf_push_i32 $rc_q $nv))
            (set $ni (i32.add $ni 1))
            (br $n1lp)))
        (br $q1lp)))

    (set $owner_cnt (call $alloc (i32.shl $nd 2)))
    (set $sole_owner (call $alloc (i32.shl $nd 2)))
    (memory.fill $sole_owner 255 (i32.shl $nd 2))
    (set $ai 0)
    (block $adone
      (loop $alp
        (br_if $adone (i32.ge_u $ai $nd))
        (when (i32.load offset=16 (call $buf_get_i32 $dep_list $ai))
          (set $h_seen (call $alloc (i32.add $nd 8)))
          (set $hq (call $buf_new 32))
          (set $nbs (call $buf_get_i32 $p1_adj $ai))
          (set $nn (call $buf_count_i32 $nbs))
          (set $ni 0)
          (block $an1
            (loop $anl1
              (br_if $an1 (i32.ge_u $ni $nn))
              (set $nv (call $buf_get_i32 $nbs $ni))
              (when
                (i32.and
                  (i32.eqz (i32.load offset=16 (call $buf_get_i32 $dep_list $nv)))
                  (i32.eqz (i32.load8_u (i32.add $h_seen $nv))))
                (i32.store8 (i32.add $h_seen $nv) 1)
                (call $buf_push_i32 $hq $nv))
              (set $ni (i32.add $ni 1))
              (br $anl1)))
          (set $hqi 0)
          (block $hqdone
            (loop $hqlp
              (br_if $hqdone (i32.ge_u $hqi (call $buf_count_i32 $hq)))
              (set $hu (call $buf_get_i32 $hq $hqi))
              (set $hqi (i32.add $hqi 1))
              (set $nbs (call $buf_get_i32 $p1_adj $hu))
              (set $nn (call $buf_count_i32 $nbs))
              (set $ni 0)
              (block $hn1
                (loop $hnl1
                  (br_if $hn1 (i32.ge_u $ni $nn))
                  (set $nv (call $buf_get_i32 $nbs $ni))
                  (when
                    (i32.and
                      (i32.eqz (i32.load offset=16 (call $buf_get_i32 $dep_list $nv)))
                      (i32.eqz (i32.load8_u (i32.add $h_seen $nv))))
                    (i32.store8 (i32.add $h_seen $nv) 1)
                    (call $buf_push_i32 $hq $nv))
                  (set $ni (i32.add $ni 1))
                  (br $hnl1)))
              (br $hqlp)))
          (set $nn (call $buf_count_i32 $hq))
          (set $ni 0)
          (block $ocdone
            (loop $oclp
              (br_if $ocdone (i32.ge_u $ni $nn))
              (set $hu (call $buf_get_i32 $hq $ni))
              (set $oc (i32.load (i32.add $owner_cnt (i32.shl $hu 2))))
              (i32.store (i32.add $owner_cnt (i32.shl $hu 2)) (i32.add $oc 1))
              (when (i32.eqz $oc)
                (i32.store (i32.add $sole_owner (i32.shl $hu 2)) $ai))
              (set $ni (i32.add $ni 1))
              (br $oclp))))
        (set $ai (i32.add $ai 1))
        (br $alp)))

    (set $absorbed (call $alloc (i32.shl $nd 2)))
    (memory.fill $absorbed 255 (i32.shl $nd 2))
    (set $removed (call $alloc (i32.add $nd 8)))
    (set $hi_idx 0)
    (block $hdone
      (loop $hlp
        (br_if $hdone (i32.ge_u $hi_idx $nd))
        (when
          (i32.and
            (i32.eqz (i32.load offset=16 (call $buf_get_i32 $dep_list $hi_idx)))
            (i32.and
              (i32.eqz (i32.load8_u (i32.add $reached $hi_idx)))
              (i32.and
                (i32.eq (i32.load (i32.add $owner_cnt (i32.shl $hi_idx 2))) 1)
                (i32.ne (i32.load (i32.add $sole_owner (i32.shl $hi_idx 2))) -1))))
          (i32.store (i32.add $absorbed (i32.shl $hi_idx 2)) (i32.load (i32.add $sole_owner (i32.shl $hi_idx 2))))
          (i32.store8 (i32.add $removed $hi_idx) 1))
        (set $hi_idx (i32.add $hi_idx 1))
        (br $hlp)))

    (set $post_mods (call $buf_new (i32.shl $nd 2)))
    (set $pa 0)
    (block $pdone
      (loop $plp
        (br_if $pdone (i32.ge_u $pa $nd))
        (when (i32.eqz (i32.load8_u (i32.add $removed $pa)))
          (set $extras (call $buf_new 16))
          (set $ph 0)
          (block $phdone
            (loop $phlp
              (br_if $phdone (i32.ge_u $ph $nd))
              (when (i32.eq (i32.load (i32.add $absorbed (i32.shl $ph 2))) $pa)
                (call $buf_push_i32 $extras (call $buf_get_i32 $dep_list $ph)))
              (set $ph (i32.add $ph 1))
              (br $phlp)))
          (if (i32.eqz (call $buf_count_i32 $extras))
            (then (call $buf_push_i32 $post_mods (call $buf_get_i32 $dep_list $pa)))
            (else (call $buf_push_i32 $post_mods (call $merge_bundled_mod_group (call $buf_get_i32 $dep_list $pa) $extras)))))
        (set $pa (i32.add $pa 1))
        (br $plp)))
    (get $post_mods))

  ;; Phase 2: Condenses SCCs (`<= 1` real namespace per SCC).
  (func $condense_bundled_mod_sccs (param $post_mods i32) (result i32)
    (local $pn         i32)
    (local $p2_adj     i32)
    (local $reach_mat  i32)
    (local $rs         i32)
    (local $vis        i32)
    (local $rq         i32)
    (local $rqi        i32)
    (local $ru         i32)
    (local $nbs        i32)
    (local $nn         i32)
    (local $ni         i32)
    (local $nv         i32)
    (local $scc_done   i32)
    (local $final_buf  i32)
    (local $su         i32)
    (local $sv         i32)
    (local $row_u      i32)
    (local $row_v      i32)
    (local $comp       i32)
    (local $cn         i32)
    (local $ci         i32)
    (local $c_idx      i32)
    (local $m          i32)
    (local $real_ns    i32)
    (local $rep_idx    i32)
    (local $first_anc  i32)
    (local $extras     i32)

    (set $pn (call $buf_count_i32 $post_mods))
    (when (i32.le_u $pn 1) (return $post_mods))
    (set $p2_adj (call $build_mod_dep_adj $post_mods))
    (set $reach_mat (call $buf_new (i32.shl $pn 2)))
    (set $rs 0)
    (block $mdone
      (loop $mlp
        (br_if $mdone (i32.ge_u $rs $pn))
        (set $vis (call $alloc (i32.add $pn 8)))
        (i32.store8 (i32.add $vis $rs) 1)
        (set $rq (call $buf_new 32))
        (call $buf_push_i32 $rq $rs)
        (set $rqi 0)
        (block $qdone
          (loop $qlp
            (br_if $qdone (i32.ge_u $rqi (call $buf_count_i32 $rq)))
            (set $ru (call $buf_get_i32 $rq $rqi))
            (set $rqi (i32.add $rqi 1))
            (set $nbs (call $buf_get_i32 $p2_adj $ru))
            (set $nn (call $buf_count_i32 $nbs))
            (set $ni 0)
            (block $ndone
              (loop $nlp
                (br_if $ndone (i32.ge_u $ni $nn))
                (set $nv (call $buf_get_i32 $nbs $ni))
                (when (i32.eqz (i32.load8_u (i32.add $vis $nv)))
                  (i32.store8 (i32.add $vis $nv) 1)
                  (call $buf_push_i32 $rq $nv))
                (set $ni (i32.add $ni 1))
                (br $nlp)))
            (br $qlp)))
        (call $buf_push_i32 $reach_mat $vis)
        (set $rs (i32.add $rs 1))
        (br $mlp)))

    (set $scc_done (call $alloc (i32.add $pn 8)))
    (set $final_buf (call $buf_new (i32.shl $pn 2)))
    (set $su 0)
    (block $sdone
      (loop $slp
        (br_if $sdone (i32.ge_u $su $pn))
        (when (i32.eqz (i32.load8_u (i32.add $scc_done $su)))
          (set $row_u (call $buf_get_i32 $reach_mat $su))
          (set $comp (call $buf_new 16))
          (set $sv $su)
          (block $vdone
            (loop $vlp
              (br_if $vdone (i32.ge_u $sv $pn))
              (when (i32.eqz (i32.load8_u (i32.add $scc_done $sv)))
                (set $row_v (call $buf_get_i32 $reach_mat $sv))
                (when
                  (i32.and
                    (i32.load8_u (i32.add $row_u $sv))
                    (i32.load8_u (i32.add $row_v $su)))
                  (i32.store8 (i32.add $scc_done $sv) 1)
                  (call $buf_push_i32 $comp $sv)))
              (set $sv (i32.add $sv 1))
              (br $vlp)))
          (set $cn (call $buf_count_i32 $comp))
          (if (i32.eq $cn 1)
            (then (call $buf_push_i32 $final_buf (call $buf_get_i32 $post_mods $su)))
            (else
              (set $real_ns (call $buf_new 16))
              (set $rep_idx -1)
              (set $first_anc -1)
              (set $ci 0)
              (block $c1done
                (loop $c1lp
                  (br_if $c1done (i32.ge_u $ci $cn))
                  (set $c_idx (call $buf_get_i32 $comp $ci))
                  (set $m (call $buf_get_i32 $post_mods $c_idx))
                  (when (i32.load offset=12 $m)
                    (call $buf_push_unique_buf $real_ns (i32.load offset=20 $m))
                    (when (i32.eq $rep_idx -1) (set $rep_idx $c_idx)))
                  (when (i32.and (i32.load offset=16 $m) (i32.eq $first_anc -1))
                    (set $first_anc $c_idx))
                  (set $ci (i32.add $ci 1))
                  (br $c1lp)))
              (if (i32.gt_u (call $buf_count_i32 $real_ns) 1)
                (then
                  (set $ci 0)
                  (block $c2done
                    (loop $c2lp
                      (br_if $c2done (i32.ge_u $ci $cn))
                      (call $buf_push_i32 $final_buf (call $buf_get_i32 $post_mods (call $buf_get_i32 $comp $ci)))
                      (set $ci (i32.add $ci 1))
                      (br $c2lp))))
                (else
                  (when (i32.eq $rep_idx -1)
                    (set $rep_idx (if (result i32) (i32.ne $first_anc -1) (then (get $first_anc)) (else (get $su)))))
                  (set $extras (call $buf_new (i32.shl $cn 2)))
                  (set $ci 0)
                  (block $c3done
                    (loop $c3lp
                      (br_if $c3done (i32.ge_u $ci $cn))
                      (set $c_idx (call $buf_get_i32 $comp $ci))
                      (when (i32.ne $c_idx $rep_idx)
                        (call $buf_push_i32 $extras (call $buf_get_i32 $post_mods $c_idx)))
                      (set $ci (i32.add $ci 1))
                      (br $c3lp)))
                  (call $buf_push_i32 $final_buf (call $merge_bundled_mod_group (call $buf_get_i32 $post_mods $rep_idx) $extras)))))))
        (set $su (i32.add $su 1))
        (br $slp)))
    (get $final_buf))

  (func $record_mod_external_refs (param $m i32) (param $ext_set i32)
    (local $locs i32)
    (local $refs i32)
    (local $rn   i32)
    (local $ri   i32)
    (local $lo   i64)
    (local $hi   i64)
    (set $locs (i32.load offset=36 $m))
    (set $refs (i32.load offset=40 $m))
    (set $rn (call $tok_count $refs))
    (set $ri 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $ri $rn))
        (set $lo (call $tok_lo $refs $ri))
        (set $hi (call $tok_hi $refs $ri))
        (when (i32.eqz (call $tok_list_contains $locs $lo $hi))
          (call $u128_set_insert $ext_set $lo $hi))
        (set $ri (i32.add $ri 1))
        (br $lp))))

  (func $render_decl_list_body (param $items_b i32) (param $ext_set i32) (result i32)
    (local $sorted   i32)
    (local $n        i32)
    (local $i        i32)
    (local $it       i32)
    (local $flip_pub i32)
    (local $dtok     i32)
    (local $out      i32)
    (set $sorted (call $sort_graph_decl_items $items_b))
    (set $n (call $buf_count_i32 $sorted))
    (set $out (call $tok_buf_new 128))
    (set $i 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $i $n))
        (set $it (call $buf_get_i32 $sorted $i))
        (set $flip_pub
          (i32.and
            (i32.eqz (i32.load offset=16 $it))
            (i32.and
              (i32.eqz (i32.load offset=20 $it))
              (call $u128_set_contains $ext_set (i64.load $it) (i64.load offset=8 $it)))))
        (set $dtok (i32.load offset=44 $it))
        (when $flip_pub (set $dtok (call $flip_decl_tokens_pub $dtok)))
        (call $tok_extend $out $dtok)
        (set $i (i32.add $i 1))
        (br $lp)))
    (get $out))

  (func $has_earlier_same_ns_mod (param $all_mods i32) (param $start i32) (param $end i32) (param $ns_b i32) (result i32)
    (local $p i32)
    (set $p $start)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $p $end))
        (when (call $buf_eq $ns_b (i32.load offset=20 (call $buf_get_i32 $all_mods $p)))
          (return 1))
        (set $p (i32.add $p 1))
        (br $lp)))
    (i32.const 0))

  (func $should_keep_caller_emit_edge (param $all_mods i32) (param $d_cnt i32) (param $i i32) (param $ns_i i32) (param $refs_i i32) (param $e i32) (result i32)
    (local $me     i32)
    (local $ns_e   i32)
    (local $locs_e i32)
    (local $rn     i32)
    (local $ri     i32)
    (when (i32.lt_u $e $i) (return 1))
    (when (i32.eq $e $i) (return 0))
    (set $me (call $buf_get_i32 $all_mods $e))
    (set $ns_e (i32.load offset=20 $me))
    (set $locs_e (i32.load offset=36 $me))
    (set $rn (call $tok_count $refs_i))
    (set $ri 0)
    (block $done
      (loop $lp
        (br_if $done (i32.ge_u $ri $rn))
        (when (call $tok_list_contains $locs_e (call $tok_lo $refs_i $ri) (call $tok_hi $refs_i $ri))
          (return 1))
        (set $ri (i32.add $ri 1))
        (br $lp)))
    (when (i32.eqz (i32.load offset=4 $ns_e)) (return 0))
    (when (call $buf_eq $ns_i $ns_e) (return 0))
    (i32.eqz (call $has_earlier_same_ns_mod $all_mods $d_cnt $i $ns_e)))

  (func $build_combined_emit_dep_adj (param $deps_list i32) (param $all_mods i32) (result i32)
    (local $d_cnt      i32)
    (local $m_cnt      i32)
    (local $raw_adj    i32)
    (local $last_idx   i32)
    (local $last_has_d i32)
    (local $di         i32)
    (local $es         i32)
    (local $en         i32)
    (local $ei         i32)
    (local $e          i32)
    (local $out_adj    i32)
    (local $i          i32)
    (local $mi         i32)
    (local $ns_i       i32)
    (local $refs_i     i32)
    (local $seen       i32)
    (local $ebuf       i32)
    (local $k          i32)

    (set $d_cnt (call $buf_count_i32 $deps_list))
    (set $m_cnt (call $buf_count_i32 $all_mods))
    (set $raw_adj (call $build_mod_dep_adj $all_mods))
    (when (i32.eqz $m_cnt) (return $raw_adj))
    (set $last_idx (i32.sub $m_cnt 1))
    (set $last_has_d 0)
    (set $di 0)
    (block $ddone
      (loop $dlp
        (br_if $ddone (i32.or $last_has_d (i32.ge_u $di $d_cnt)))
        (set $es (call $buf_get_i32 $raw_adj $di))
        (set $en (call $buf_count_i32 $es))
        (set $ei 0)
        (block $edone
          (loop $elp
            (br_if $edone (i32.ge_u $ei $en))
            (when (i32.eq (call $buf_get_i32 $es $ei) $last_idx)
              (set $last_has_d 1)
              (br $edone))
            (set $ei (i32.add $ei 1))
            (br $elp)))
        (set $di (i32.add $di 1))
        (br $dlp)))

    (set $out_adj (call $buf_new (i32.shl $m_cnt 2)))
    (set $i 0)
    (block $idone
      (loop $ilp
        (br_if $idone (i32.ge_u $i $m_cnt))
        (if (i32.lt_u $i $d_cnt)
          (then (call $buf_push_i32 $out_adj (call $buf_get_i32 $raw_adj $i)))
          (else
            (set $seen (call $alloc (i32.add $m_cnt 8)))
            (set $ebuf (call $buf_new 32))
            (set $mi (call $buf_get_i32 $all_mods $i))
            (set $ns_i (i32.load offset=20 $mi))
            (set $refs_i (i32.load offset=40 $mi))
            (set $es (call $buf_get_i32 $raw_adj $i))
            (set $en (call $buf_count_i32 $es))
            (set $ei 0)
            (block $k1done
              (loop $k1lp
                (br_if $k1done (i32.ge_u $ei $en))
                (set $e (call $buf_get_i32 $es $ei))
                (when (call $should_keep_caller_emit_edge $all_mods $d_cnt $i $ns_i $refs_i $e)
                  (i32.store8 (i32.add $seen $e) 1)
                  (call $buf_push_i32 $ebuf $e))
                (set $ei (i32.add $ei 1))
                (br $k1lp)))
            (when (i32.gt_u (i32.load offset=4 $ns_i) 0)
              (set $k $d_cnt)
              (block $k2done
                (loop $k2lp
                  (br_if $k2done (i32.ge_u $k $i))
                  (when (i32.eqz (i32.load8_u (i32.add $seen $k)))
                    (when (call $buf_eq $ns_i (i32.load offset=20 (call $buf_get_i32 $all_mods $k)))
                      (i32.store8 (i32.add $seen $k) 1)
                      (call $buf_push_i32 $ebuf $k)))
                  (set $k (i32.add $k 1))
                  (br $k2lp))))
            (when (i32.and (i32.eq $i $last_idx) (i32.eqz $last_has_d))
              (set $k 0)
              (block $k3done
                (loop $k3lp
                  (br_if $k3done (i32.ge_u $k $last_idx))
                  (when (i32.eqz (i32.load8_u (i32.add $seen $k)))
                    (i32.store8 (i32.add $seen $k) 1)
                    (call $buf_push_i32 $ebuf $k))
                  (set $k (i32.add $k 1))
                  (br $k3lp))))
            (call $buf_push_i32 $out_adj $ebuf)))
        (set $i (i32.add $i 1))
        (br $ilp)))
    (get $out_adj))

  (func $scan_top_decl_sig_refs (param $tb i32) (result i32)
    (local $n         i32)
    (local $i         i32)
    (local $head      i32)
    (local $p         i32)
    (local $sig_start i32)
    (local $ty_end    i32)
    (local $cp        i32)
    (set $n (call $tok_count $tb))
    (set $i (call $skip_all_comments $tb 0))
    (when (i32.and (i32.lt_u $i $n) (i32.eq (call $tok_cp $tb $i) $DC_STAGE_L_INTERNAL_ITEM))
      (set $i (call $skip_all_comments $tb (i32.add $i 1))))
    (when (i32.ge_u $i $n) (return (call $tok_buf_new 2)))
    (set $head (call $tok_cp $tb $i))
    (when (i32.or (i32.eq $head $DC_DECLARE_CONST) (i32.eq $head $DC_DECLARE_PUB))
      (set $p (i32.add $i 1))
      (when (i32.eqz (call $read_tok_opt_atom $tb $p)) (return (call $tok_buf_new 2)))
      (set $p $ret_i32_a)
      (set $ty_end (call $skip_token_dc_type $tb $p))
      (return
        (call $scan_dc_refs_in_range
          $tb
          $p
          (if (result i32) (i32.lt_u $ty_end $n) (then (get $ty_end)) (else (get $n))))))
    (when (i32.ne $head $DC_BEGIN_ROUTINE_DECL) (return (call $tok_buf_new 2)))
    (set $p (i32.add $i 2))
    (when (i32.eqz (call $read_tok_opt_atom $tb $p)) (return (call $tok_buf_new 2)))
    (set $sig_start $ret_i32_a)
    (set $p (call $skip_all_comments $tb (call $skip_token_dc_type $tb $sig_start)))
    (when (i32.lt_u $p $n)
      (if (i32.eq (call $tok_cp $tb $p) $DC_OPTIONAL_ABSENT)
        (then (set $p (i32.add $p 1)))
        (else
          (when (i32.eq (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER)
            (when (call $read_ident_bytes $tb $p) (set $p $ret_i32_b))))))
    (block $pdone
      (loop $plp
        (set $p (call $skip_all_comments $tb $p))
        (br_if $pdone (i32.ge_u $p $n))
        (set $cp (call $tok_cp $tb $p))
        (if (i32.eq $cp $DC_PARAM_SLURPY)
          (then (set $p (call $skip_all_comments $tb (i32.add $p 1))))
          (else (br_if $pdone (i32.ne $cp $DC_ROUTINE_PARAM))))
        (br_if $pdone (i32.or (i32.ge_u $p $n) (i32.ne (call $tok_cp $tb $p) $DC_ROUTINE_PARAM)))
        (set $p (call $skip_all_comments $tb (call $skip_token_dc_type $tb (i32.add $p 1))))
        (when (i32.and (i32.lt_u $p $n) (i32.eq (call $tok_cp $tb $p) $DC_BEGIN_IDENTIFIER))
          (when (call $read_ident_bytes $tb $p) (set $p $ret_i32_b)))
        (br $plp)))
    (call $scan_dc_refs_in_range
      $tb
      $sig_start
      (if (result i32) (i32.lt_u $p $n) (then (get $p)) (else (get $n)))))

  (func $propagate_ext_ref_sig_types (param $final_mods i32) (param $ext_set i32)
    (local $fm_cnt   i32)
    (local $changed  i32)
    (local $mi       i32)
    (local $fm       i32)
    (local $items_b  i32)
    (local $in       i32)
    (local $ii       i32)
    (local $it       i32)
    (local $sig_refs i32)
    (local $sn       i32)
    (local $si       i32)
    (local $slo      i64)
    (local $shi      i64)
    (set $fm_cnt (call $buf_count_i32 $final_mods))
    (set $changed 1)
    (block $odone
      (loop $olp
        (br_if $odone (i32.eqz $changed))
        (set $changed 0)
        (set $mi 0)
        (block $mdone
          (loop $mlp
            (br_if $mdone (i32.ge_u $mi $fm_cnt))
            (set $fm (call $buf_get_i32 $final_mods $mi))
            (set $items_b (i32.load offset=44 $fm))
            (set $in (call $buf_count_i32 $items_b))
            (set $ii 0)
            (block $idone
              (loop $ilp
                (br_if $idone (i32.ge_u $ii $in))
                (set $it (call $buf_get_i32 $items_b $ii))
                (when
                  (i32.and
                    (i32.eqz (i32.load offset=20 $it))
                    (call $u128_set_contains $ext_set (i64.load $it) (i64.load offset=8 $it)))
                  (set $sig_refs
                    (if (result i32) (i32.eqz (i32.load offset=24 $it))
                      (then (i32.load offset=40 $it))
                      (else (call $scan_top_decl_sig_refs (i32.load offset=44 $it)))))
                  (set $sn (call $tok_count $sig_refs))
                  (set $si 0)
                  (block $sdone
                    (loop $slp
                      (br_if $sdone (i32.ge_u $si $sn))
                      (set $slo (call $tok_lo $sig_refs $si))
                      (set $shi (call $tok_hi $sig_refs $si))
                      (when (i32.eqz (call $u128_set_contains $ext_set $slo $shi))
                        (call $u128_set_insert $ext_set $slo $shi)
                        (set $changed 1))
                      (set $si (i32.add $si 1))
                      (br $slp))))
                (set $ii (i32.add $ii 1))
                (br $ilp)))
            (set $mi (i32.add $mi 1))
            (br $mlp)))
        (br $olp))))

  ;; Phases 3 & 4: Renders `$final_mods` and emits in topological order with `$caller_mods` / `$caller_tb`.
  (func $render_and_topo_emit_mods (param $caller_mods i32) (param $final_mods i32) (param $caller_tb i32) (result i32)
    (local $ext_set    i32)
    (local $cm_cnt     i32)
    (local $fm_cnt     i32)
    (local $i          i32)
    (local $fm         i32)
    (local $uses_tb    i32)
    (local $body_tb    i32)
    (local $mod_tb     i32)
    (local $multi_call i32)
    (local $emit_list  i32)
    (local $m_cnt      i32)
    (local $p4_adj     i32)
    (local $emitted    i32)
    (local $final_out  i32)
    (local $emit_cnt   i32)
    (local $pick       i32)
    (local $ci         i32)
    (local $ready      i32)
    (local $deps       i32)
    (local $dn         i32)
    (local $di         i32)

    (set $ext_set (call $u128_set_new))
    (set $cm_cnt (call $buf_count_i32 $caller_mods))
    (set $i 0)
    (block $c1done
      (loop $c1lp
        (br_if $c1done (i32.ge_u $i $cm_cnt))
        (call $record_mod_external_refs (call $buf_get_i32 $caller_mods $i) $ext_set)
        (set $i (i32.add $i 1))
        (br $c1lp)))
    (set $fm_cnt (call $buf_count_i32 $final_mods))
    (set $i 0)
    (block $f1done
      (loop $f1lp
        (br_if $f1done (i32.ge_u $i $fm_cnt))
        (call $record_mod_external_refs (call $buf_get_i32 $final_mods $i) $ext_set)
        (set $i (i32.add $i 1))
        (br $f1lp)))
    (call $propagate_ext_ref_sig_types $final_mods $ext_set)

    (set $i 0)
    (block $f2done
      (loop $f2lp
        (br_if $f2done (i32.ge_u $i $fm_cnt))
        (set $fm (call $buf_get_i32 $final_mods $i))
        (set $uses_tb (call $extract_top_use_items (i32.load offset=32 $fm) (i32.load offset=20 $fm)))
        (set $body_tb (call $render_decl_list_body (i32.load offset=44 $fm) $ext_set))
        (set $mod_tb (call $build_synthetic_stage1_module 1 (i32.load offset=24 $fm) $uses_tb $body_tb))
        (i32.store offset=32 $fm $uses_tb)
        (i32.store offset=48 $fm $mod_tb)
        (set $i (i32.add $i 1))
        (br $f2lp)))

    (set $multi_call (i32.gt_u $cm_cnt 1))
    (if $multi_call
      (then
        (set $emit_list (call $buf_new (i32.shl (i32.add $fm_cnt $cm_cnt) 2)))
        (call $buf_push_bytes $emit_list (i32.load $final_mods) (i32.load offset=4 $final_mods))
        (call $buf_push_bytes $emit_list (i32.load $caller_mods) (i32.load offset=4 $caller_mods))
        (set $p4_adj (call $build_combined_emit_dep_adj $final_mods $emit_list)))
      (else
        (set $emit_list $final_mods)
        (set $p4_adj (call $build_mod_dep_adj $emit_list))))

    (set $m_cnt (call $buf_count_i32 $emit_list))
    (set $emitted (call $alloc (i32.add $m_cnt 8)))
    (set $final_out (call $tok_buf_new (i32.add (call $tok_count $caller_tb) 1024)))
    (set $emit_cnt 0)
    (block $edone
      (loop $elp
        (br_if $edone (i32.ge_u $emit_cnt $m_cnt))
        (set $pick -1)
        (set $ci 0)
        (block $pdone
          (loop $plp
            (br_if $pdone (i32.ge_u $ci $m_cnt))
            (when (i32.eqz (i32.load8_u (i32.add $emitted $ci)))
              (set $ready 1)
              (set $deps (call $buf_get_i32 $p4_adj $ci))
              (set $dn (call $buf_count_i32 $deps))
              (set $di 0)
              (block $ddone
                (loop $dlp
                  (br_if $ddone (i32.ge_u $di $dn))
                  (when (i32.eqz (i32.load8_u (i32.add $emitted (call $buf_get_i32 $deps $di))))
                    (set $ready 0)
                    (br $ddone))
                  (set $di (i32.add $di 1))
                  (br $dlp)))
              (when $ready
                (set $pick $ci)
                (br $pdone)))
            (set $ci (i32.add $ci 1))
            (br $plp)))
        (when (i32.eq $pick -1)
          (set $ci 0)
          (block $fbdone
            (loop $fblp
              (br_if $fbdone (i32.ge_u $ci $m_cnt))
              (when (i32.eqz (i32.load8_u (i32.add $emitted $ci)))
                (set $pick $ci)
                (br $fbdone))
              (set $ci (i32.add $ci 1))
              (br $fblp))))
        (br_if $edone (i32.eq $pick -1))
        (i32.store8 (i32.add $emitted $pick) 1)
        (call $tok_extend $final_out (i32.load offset=48 (call $buf_get_i32 $emit_list $pick)))
        (set $emit_cnt (i32.add $emit_cnt 1))
        (br $elp)))
    (when (i32.eqz $multi_call)
      (call $tok_extend $final_out $caller_tb))
    (get $final_out))

  ;; Prepends the Stage 0 `.WASM` operator KV map (`Dc 559 275 275 ... Dc 560`) ahead of `$mod_stream_tb`.
  (func $prepend_stage0_kv_map (param $mod_stream_tb i32) (result i32)
    (local $present_tb i32)
    (local $seen_op    i32)
    (local $mn         i32)
    (local $mi         i32)
    (local $cp         i32)
    (local $op_idx     i32)
    (local $out        i32)
    (local $on         i32)
    (local $oi         i32)
    (local $op_cp      i32)
    (local $seen_ctx   i32)
    (local $p_idx      i32)
    (local $pred_cp    i32)
    (local $props      i32)
    (local $pn         i32)
    (local $pi         i32)
    (local $pe         i32)
    (local $val_lo     i64)
    (local $val_hi     i64)
    (local $ctxs       i32)
    (local $cn         i32)
    (local $ci         i32)
    (local $ct         i32)
    (local $tag        i32)
    (local $raw_wasm   i32)
    (local $wasm_tb    i32)
    (local $ctx_lo     i64)
    (local $ctx_hi     i64)
    (local $ctx_tb     i32)
    (local $dup_ctx    i32)
    (local $sci        i32)
    (local $scn        i32)
    (local $cti        i32)
    (local $ctn        i32)

    (set $present_tb (call $tok_buf_new 32))
    (call $tok_push_cp $present_tb $DC_STAGEL_BUF_NEW)
    (set $seen_op (call $alloc 128))
    (i32.store8 (i32.add $seen_op 68) 1) ;; 2580 - 2512 = 68

    (set $mn (call $tok_count $mod_stream_tb))
    (set $mi 0)
    (block $mdone
      (loop $mlp
        (br_if $mdone (i32.ge_u $mi $mn))
        (set $cp (call $tok_cp $mod_stream_tb $mi))
        (when
          (i32.or
            (i32.and (i32.ge_s $cp $DC_ADD_OP) (i32.le_s $cp $DC_SEQ_CONCAT_OP))
            (i32.or
              (i32.and (i32.ge_s $cp $DC_STAGEL_BUF_NEW) (i32.le_s $cp $DC_STAGEL_BUF_FREEZE))
              (i32.eq $cp $DC_REQUEST_HOST_CAPABILITY_OP)))
          (set $op_idx (i32.sub $cp $DC_ADD_OP))
          (when (i32.eqz (i32.load8_u (i32.add $seen_op $op_idx)))
            (i32.store8 (i32.add $seen_op $op_idx) 1)
            (call $tok_push_cp $present_tb $cp))
          (if (i32.eq $cp $DC_EQ_OP)
            (then
              (when (i32.eqz (i32.load8_u (i32.add $seen_op 24)))
                (i32.store8 (i32.add $seen_op 24) 1)
                (call $tok_push_cp $present_tb $DC_NE_OP)))
            (else
              (when (i32.eq $cp $DC_NE_OP)
                (when (i32.eqz (i32.load8_u (i32.add $seen_op 23)))
                  (i32.store8 (i32.add $seen_op 23) 1)
                  (call $tok_push_cp $present_tb $DC_EQ_OP))))))
        (set $mi (i32.add $mi 1))
        (br $mlp)))

    (set $out (call $tok_buf_new (i32.add $mn 512)))
    (call $tok_push_cp $out $DC_BEGIN_KV_MAP)
    (call $tok_push_cp $out $DC_TYPE_ANY)
    (call $tok_push_cp $out $DC_TYPE_ANY)

    (set $on (call $tok_count $present_tb))
    (set $oi 0)
    (block $odone
      (loop $olp
        (br_if $odone (i32.ge_u $oi $on))
        (set $op_cp (call $tok_cp $present_tb $oi))
        (set $seen_ctx (call $buf_new 16))
        (set $p_idx 0)
        (block $pdone
          (loop $plp
            (br_if $pdone (i32.ge_u $p_idx 3))
            (set $pred_cp
              (if (result i32) (i32.eqz $p_idx)
                (then (i32.const $DC_CANONICAL_DECOMP))
                (else
                  (if (result i32) (i32.eq $p_idx 1)
                    (then (i32.const $DC_DECOMPOSITION))
                    (else (i32.const $DC_SEMANTIC_DECOMP))))))
            (set $props (call $query_multi_property (i64.extend_i32_u $op_cp) (i64.const 0) $pred_cp))
            (when (i32.eqz $props) (return 0))
            (set $pn (call $buf_count_i32 $props))
            (set $pi 0)
            (block $idone
              (loop $ilp
                (br_if $idone (i32.ge_u $pi $pn))
                (set $pe (call $buf_get_i32 $props $pi))
                (set $val_lo (i64.load offset=8 $pe))
                (set $val_hi (i64.load offset=16 $pe))
                (when (call $u128_is_sys_id $val_lo $val_hi)
                  (set $ctxs (call $query_active_triples $DC_IN_CONTEXT_OF 1 (i64.load $pe) (i64.const 0) 0 (i64.const 0) (i64.const 0)))
                  (when (i32.eqz $ctxs) (return 0))
                  (set $cn (call $buf_count_i32 $ctxs))
                  (when (i32.gt_u $cn 0)
                    (set $tag (call $query_active_node_expanded $val_lo))
                    (when (i32.eq $tag 2) (return 0))
                    (when (i32.eq $tag 1)
                      (set $raw_wasm $ret_i32_a)
                      (when
                        (i32.or
                          (call $tokens_start_wasm_def $raw_wasm)
                          (call $tokens_contain_wasm_short_range $raw_wasm))
                        (if (i32.eq (call $tok_cp $raw_wasm 0) $DC_BEGIN_WASM_PROGRAM)
                          (then (set $wasm_tb $raw_wasm))
                          (else
                            (set $wasm_tb (call $tok_buf_new (i32.add (call $tok_count $raw_wasm) 2)))
                            (call $tok_push_cp $wasm_tb $DC_BEGIN_WASM_PROGRAM)
                            (call $tok_extend $wasm_tb $raw_wasm)
                            (call $tok_push_cp $wasm_tb $DC_END_WASM_PROGRAM)))
                        (set $ci 0)
                        (block $cdone
                          (loop $clp
                            (br_if $cdone (i32.ge_u $ci $cn))
                            (set $ct (call $buf_get_i32 $ctxs $ci))
                            (set $ctx_lo (i64.load offset=24 $ct))
                            (set $ctx_hi (i64.load offset=32 $ct))
                            (set $ctx_tb 0)
                            (if (call $u128_is_sys_id $ctx_lo $ctx_hi)
                              (then
                                (set $tag (call $query_active_node_raw $ctx_lo))
                                (when (i32.eq $tag 2) (return 0))
                                (when (i32.eq $tag 1) (set $ctx_tb $ret_i32_a)))
                              (else
                                (set $ctx_tb (call $tok_buf_new 4))
                                (call $tok_push $ctx_tb $ctx_lo $ctx_hi)))
                            (when $ctx_tb
                              (set $dup_ctx 0)
                              (set $scn (call $buf_count_i32 $seen_ctx))
                              (set $sci 0)
                              (block $scdone
                                (loop $sclp
                                  (br_if $scdone (i32.ge_u $sci $scn))
                                  (when (call $tok_list_eq (call $buf_get_i32 $seen_ctx $sci) $ctx_tb)
                                    (set $dup_ctx 1)
                                    (br $scdone))
                                  (set $sci (i32.add $sci 1))
                                  (br $sclp)))
                              (when (i32.eqz $dup_ctx)
                                (call $buf_push_i32 $seen_ctx $ctx_tb)
                                (call $tok_push_cp $out $DC_BEGIN_KV_PAIR)
                                (call $tok_push_cp $out $DC_BEGIN_LIST)
                                (call $tok_push_cp $out $DC_TYPE_ANY)
                                (call $tok_push_cp $out $op_cp)
                                (set $ctn (call $tok_count $ctx_tb))
                                (set $cti 0)
                                (block $ctdone
                                  (loop $ctlp
                                    (br_if $ctdone (i32.ge_u $cti $ctn))
                                    (call $tok_push_cp $out $DC_LIST_SEP)
                                    (call $tok_push $out (call $tok_lo $ctx_tb $cti) (call $tok_hi $ctx_tb $cti))
                                    (set $cti (i32.add $cti 1))
                                    (br $ctlp)))
                                (call $tok_push_cp $out $DC_END_LIST)
                                (call $tok_push_cp $out $DC_LIST_SEP)
                                (call $tok_extend $out $wasm_tb)
                                (call $tok_push_cp $out $DC_END_KV_PAIR)))
                            (set $ci (i32.add $ci 1))
                            (br $clp)))))))
                (set $pi (i32.add $pi 1))
                (br $ilp)))
            (set $p_idx (i32.add $p_idx 1))
            (br $plp)))
        (set $oi (i32.add $oi 1))
        (br $olp)))

    (call $tok_push_cp $out $DC_END_KV_MAP)
    (call $tok_extend $out $mod_stream_tb)
    (get $out))

  ;; Validates that `($rout_lo, $rout_hi)` resolves to a pure Stage 1 `(l/u8 -> l/u8)` routine.
  ;; Returns `1` valid, `0` invalid (setting `$err_toks`).
  (func $is_type_slice_l_u8 (param $tb i32) (param $start i32) (param $end i32) (result i32)
    (local $p1 i32)
    (local $p2 i32)
    (local $p3 i32)
    (set $p1 (call $skip_all_comments $tb $start))
    (when (i32.or (i32.ge_u $p1 $end) (i32.ne (call $tok_cp $tb $p1) $DC_STAGEL_LIST_TYPE))
      (return 0))
    (set $p2 (call $skip_all_comments $tb (i32.add $p1 1)))
    (when (i32.or (i32.ge_u $p2 $end) (i32.ne (call $tok_cp $tb $p2) $FMT_U8))
      (return 0))
    (set $p3 (call $skip_all_comments $tb (i32.add $p2 1)))
    (i32.eq $p3 $end))

  (func $validate_stage1_bytes_routine (param $rout_lo i64) (param $rout_hi i64) (result i32)
    (local $tag       i32)
    (local $st        i32)
    (local $n         i32)
    (local $first     i32)
    (local $ret_start i32)
    (local $ret_end   i32)
    (local $p_start   i32)
    (local $p_ty_s    i32)
    (local $p_ty_e    i32)
    (local $after_p   i32)
    (local $decl      i32)
    (local $pos       i32)

    (set $tag (call $resolve_stage1_decomp $rout_lo $rout_hi))
    (when (i32.eq $tag 2) (return 0))
    (when (i32.ne $tag 1)
      ;; "No Stage1 fn"
      (call $set_err_short 12 (i64.const 0x6567617453206f4e) (i64.const 0x6e662031))
      (return 0))
    (set $st (call $strip_leading_comments $ret_i32_a))
    (set $n (call $tok_count $st))
    (when (i32.lt_u $n 6)
      (call $set_err_short 12 (i64.const 0x6567617453206f4e) (i64.const 0x6e662031))
      (return 0))
    (set $first (call $tok_cp $st 0))

    ;; Case 1: Anonymous `Dc 2240 .. Dc 2241` routine value node
    (when (i32.eq $first $DC_BEGIN_ROUTINE)
      (when (i32.ne (call $tok_cp $st (i32.sub $n 1)) $DC_END_ROUTINE)
        (call $set_err_short 12 (i64.const 0x6567617453206f4e) (i64.const 0x6e662031))
        (return 0))
      (set $ret_start (call $skip_all_comments $st 1))
      (set $ret_end (call $skip_token_dc_type $st $ret_start))
      (set $p_start (call $skip_all_comments $st $ret_end))
      (when (i32.or (i32.ge_u $p_start $n) (i32.ne (call $tok_cp $st $p_start) $DC_ROUTINE_PARAM))
        ;; "Bad fn sig"
        (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
        (return 0))
      (set $p_ty_s (i32.add $p_start 1))
      (set $p_ty_e (call $skip_token_dc_type $st $p_ty_s))
      (when (i32.eqz (call $read_ident_bytes $st $p_ty_e))
        (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
        (return 0))
      (set $after_p (call $skip_all_comments $st $ret_i32_b))
      (when
        (i32.and
          (i32.lt_u $after_p $n)
          (i32.or (i32.eq (call $tok_cp $st $after_p) $DC_ROUTINE_PARAM) (i32.eq (call $tok_cp $st $after_p) $DC_PARAM_SLURPY)))
        (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
        (return 0))
      (when
        (i32.eqz
          (i32.and
            (call $is_type_slice_l_u8 $st $ret_start $ret_end)
            (call $is_type_slice_l_u8 $st $p_ty_s $p_ty_e)))
        (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
        (return 0))
      (return 1))

    ;; Case 2: Module-wrapped or standalone `Dc 2203 .. Dc 2204` routine declaration
    (set $decl $st)
    (when (i32.eq $first $DC_BEGIN_MODULE)
      (set $pos (call $skip_all_comments $st 1))
      (if (i32.eq (call $tok_cp $st $pos) $DC_NAMESPACE_DECL)
        (then
          (when (i32.eqz (call $read_filepath_segs $st (i32.add $pos 1)))
            (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
            (return 0))
          (set $pos $ret_i32_b))
        (else (set $pos (i32.add $pos 1))))
      (block $udone
        (loop $ulp
          (set $pos (call $skip_all_comments $st $pos))
          (br_if $udone (i32.or (i32.ge_u $pos $n) (i32.ne (call $tok_cp $st $pos) $DC_BEGIN_USE_IMPORT)))
          (set $pos (call $skip_balanced_frame $st $pos $DC_BEGIN_USE_IMPORT $DC_END_USE_IMPORT))
          (br $ulp)))
      (set $pos (call $skip_all_comments $st $pos))
      (when (i32.ge_u $pos (i32.sub $n 1))
        (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
        (return 0))
      (set $decl (call $tok_slice $st $pos (i32.sub $n 1))))

    (set $n (call $tok_count $decl))
    (when
      (i32.or
        (i32.lt_u $n 6)
        (i32.or
          (i32.ne (call $tok_cp $decl 0) $DC_BEGIN_ROUTINE_DECL)
          (i32.or
            (i32.ne (call $tok_cp $decl (i32.sub $n 1)) $DC_END_ROUTINE_DECL)
            (i32.ne (call $tok_cp $decl 1) $DC_BOOLEAN_TRUE))))
      (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
      (return 0))
    (when (i32.eqz (call $read_tok_opt_atom $decl 2))
      (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
      (return 0))
    (when (i32.and $ret_i32_b (i32.eqz (call $u128_eq $ret_i64_lo $ret_i64_hi $rout_lo $rout_hi)))
      (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
      (return 0))
    (set $ret_start $ret_i32_a)
    (set $ret_end (call $skip_token_dc_type $decl $ret_start))
    (if (i32.eq (call $tok_cp $decl $ret_end) $DC_BEGIN_IDENTIFIER)
      (then
        (when (i32.eqz (call $read_ident_bytes $decl $ret_end))
          (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
          (return 0))
        (set $p_start (call $skip_all_comments $decl $ret_i32_b)))
      (else
        (when (i32.eqz (call $read_tok_atom $decl $ret_end))
          (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
          (return 0))
        (set $p_start (call $skip_all_comments $decl $ret_i32_a))))
    (when (i32.or (i32.ge_u $p_start $n) (i32.ne (call $tok_cp $decl $p_start) $DC_ROUTINE_PARAM))
      (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
      (return 0))
    (set $p_ty_s (i32.add $p_start 1))
    (set $p_ty_e (call $skip_token_dc_type $decl $p_ty_s))
    (when (i32.eqz (call $read_ident_bytes $decl $p_ty_e))
      (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
      (return 0))
    (set $after_p (call $skip_all_comments $decl $ret_i32_b))
    (when
      (i32.and
        (i32.lt_u $after_p $n)
        (i32.or (i32.eq (call $tok_cp $decl $after_p) $DC_ROUTINE_PARAM) (i32.eq (call $tok_cp $decl $after_p) $DC_PARAM_SLURPY)))
      (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
      (return 0))
    (when
      (i32.eqz
        (i32.and
          (call $is_type_slice_l_u8 $decl $ret_start $ret_end)
          (call $is_type_slice_l_u8 $decl $p_ty_s $p_ty_e)))
      (call $set_err_short 10 (i64.const 0x73206e6620646142) (i64.const 0x6769))
      (return 0))
    (i32.const 1))

  ;; ---------------------------------------------------------------------------
  ;; 6. Exported Entrypoint (`step`)
  ;; ---------------------------------------------------------------------------

  (func $finish_with_toks (param $tb i32) (result i32)
    (local $out_b i32)
    (set $out_b (call $encode_dctf_stream $tb))
    (i32.store $MB_OUT_PTR (i32.load $out_b))
    (i32.store $MB_OUT_LEN (i32.load offset=4 $out_b))
    (i32.const 0))

  ;; Parses `[pin_description]` (`Dc 1965..1966` or pre-cutover `Dc 641 <pin>`) after `Dc 1938`
  ;; at `$pos`. On success writes the effective System-block pin to `$ret_i64_lo` and returns
  ;; the cursor index past the pin description (> 0); returns 0 on malformed/unknown clauses.
  (func $parse_1938_pin_desc_at (param $in_tb i32) (param $pos i32) (param $n i32) (result i32)
    (local $head     i32)
    (local $cur      i32)
    (local $tok      i32)
    (local $has_sys  i32)
    (local $has_glob i32)
    (local $sys_lo   i64)
    (local $glob_lo  i64)

    (when (i32.ge_u $pos $n) (return 0))
    (set $head (call $tok_cp $in_tb $pos))
    (when (i32.eq $head $DC_BEGIN_PIN_DESCRIPTION)
      (set $cur (call $skip_all_comments $in_tb (i32.add $pos 1)))
      (block $done
        (loop $lp
          (when (i32.ge_u $cur $n) (return 0))
          (set $tok (call $tok_cp $in_tb $cur))
          (when (i32.eq $tok $DC_END_PIN_DESCRIPTION)
            (set $cur (i32.add $cur 1))
            (br $done))
          (if (i32.eq $tok $DC_SYSTEM_MOST_RECENT_NODE_ID)
            (then
              (when $has_sys (return 0))
              (set $cur (call $skip_all_comments $in_tb (i32.add $cur 1)))
              (when (i32.or (i32.ge_u $cur $n) (i32.eq (call $tok_cp $in_tb $cur) $DC_END_PIN_DESCRIPTION))
                (return 0))
              (when (i32.eqz (call $read_tok_atom $in_tb $cur)) (return 0))
              (when (i32.eqz (call $u128_is_sys_id $ret_i64_lo $ret_i64_hi)) (return 0))
              (set $has_sys 1)
              (set $sys_lo $ret_i64_lo)
              (set $cur (call $skip_all_comments $in_tb $ret_i32_a)))
            (else
              (if (i32.eq $tok $DC_MOST_RECENT_GLOBAL_NODE_ID)
                (then
                  (when $has_glob (return 0))
                  (set $cur (call $skip_all_comments $in_tb (i32.add $cur 1)))
                  (when (i32.or (i32.ge_u $cur $n) (i32.eq (call $tok_cp $in_tb $cur) $DC_END_PIN_DESCRIPTION))
                    (return 0))
                  (when (i32.eqz (call $read_tok_atom $in_tb $cur)) (return 0))
                  (when (i32.eqz (call $u128_is_sys_id $ret_i64_lo $ret_i64_hi)) (return 0))
                  (set $has_glob 1)
                  (set $glob_lo $ret_i64_lo)
                  (set $cur (call $skip_all_comments $in_tb $ret_i32_a)))
                (else
                  (return 0)))))
          (br $lp)))
      (when (i32.eqz (i32.or $has_sys $has_glob)) (return 0))
      (when (i32.and (i32.and $has_sys $has_glob) (i64.gt_u $sys_lo $glob_lo))
        (return 0))
      (global.set $ret_i64_lo (if (result i64) $has_sys (then (local.get $sys_lo)) (else (local.get $glob_lo))))
      (return $cur))

    (when (i32.eq $head $DC_SYSTEM_MOST_RECENT_NODE_ID)
      (set $cur (i32.add $pos 1))
      (when (i32.eqz (call $read_tok_atom $in_tb $cur)) (return 0))
      (when (i32.eqz (call $u128_is_sys_id $ret_i64_lo $ret_i64_hi)) (return 0))
      (return $ret_i32_a))

    (i32.const 0))

  (func (export "step") (result i32)
    (local $in_ptr      i32)
    (local $in_len      i32)
    (local $in_end      i32)
    (local $in_copy     i32)
    (local $in_tb       i32)
    (local $n           i32)
    (local $pos         i32)
    (local $wm          i64)
    (local $rout_lo     i64)
    (local $rout_hi     i64)
    (local $after_atom  i32)
    (local $caller_tb   i32)
    (local $caller_mods i32)
    (local $dep_list    i32)
    (local $caller_set  i32)
    (local $hdr_mode    i32)
    (local $any_hdr     i32)
    (local $cmi         i32)
    (local $cmn         i32)
    (local $cm_ptr      i32)
    (local $post_mods   i32)
    (local $final_mods  i32)
    (local $bundled_tb  i32)
    (local $with_kv_tb  i32)

    (set $in_ptr (i32.load $MB_IN_PTR))
    (set $in_len (i32.load $MB_IN_LEN))
    (set $in_end (i32.add $in_ptr $in_len))
    (when (i32.lt_u $in_end $in_ptr) (unreachable))

    ;; Advance `$__heap_ptr` safely past the initial mailbox slice before allocating.
    (global.set $__heap_ptr
      (i32.and
        (i32.add
          (if (result i32) (i32.gt_u $in_end 256) (then (get $in_end)) (else (i32.const 256)))
          15)
        -16))
    (global.set $has_pin 0)
    (global.set $pin_id (i64.const 0))
    (global.set $err_toks 0)
    (call $init_raw_caches)

    ;; Copy input bytes into permanent heap arena before any capability yield.
    (set $in_copy (call $alloc (i32.add $in_len 8)))
    (when (i32.gt_u $in_len 0)
      (memory.copy $in_copy $in_ptr $in_len))

    (set $in_tb (call $decode_dctf_stream $in_copy $in_len))
    (when (i32.eqz $in_tb)
      ;; "Bad in DcTF"
      (call $set_err_short 11 (i64.const 0x44206e6920646142) (i64.const 0x465463))
      (return (call $finish_with_toks (global.get $err_toks))))

    (set $n (call $tok_count $in_tb))
    (set $pos (call $skip_all_comments $in_tb 0))
    (when (i32.ge_u $pos $n)
      ;; "Empty input"
      (call $set_err_short 11 (i64.const 0x6e69207974706d45) (i64.const 0x747570))
      (return (call $finish_with_toks (global.get $err_toks))))

    ;; Optional leading `Dc 1938 (Dc 1965 .. Dc 1966)` header
    (when (i32.eq (call $tok_cp $in_tb $pos) $DC_RESOLVE_TO_PIN)
      (set $pos (call $skip_all_comments $in_tb (i32.add $pos 1)))
      (set $after_atom (call $parse_1938_pin_desc_at $in_tb $pos $n))
      (when (i32.eqz $after_atom)
        ;; "Bad 1938 pin"
        (call $set_err_short 12 (i64.const 0x3833393120646142) (i64.const 0x6e697020))
        (return (call $finish_with_toks (global.get $err_toks))))
      (set $rout_lo $ret_i64_lo)
      (set $pos (call $skip_all_comments $in_tb $after_atom))
      (set $wm (call $raw_query_watermark))
      (when (i64.lt_s $wm (i64.const 0))
        (return (call $finish_with_toks (global.get $err_toks))))
      (when (i32.or (i64.eqz $wm) (i64.gt_u $rout_lo $wm))
        ;; "Pin > graph"
        (call $set_err_short 11 (i64.const 0x7267203e206e6950) (i64.const 0x687061))
        (return (call $finish_with_toks (global.get $err_toks))))
      (when (i64.lt_u $rout_lo $wm)
        (global.set $has_pin 1)
        (global.set $pin_id $rout_lo)))

    (when (i32.ge_u $pos $n)
      (call $set_err_short 11 (i64.const 0x6e69207974706d45) (i64.const 0x747570))
      (return (call $finish_with_toks (global.get $err_toks))))

    ;; Dispatch: either a single Stage 1 routine Dc token or a `Dc 2192..2193` module stream.
    (if (i32.ne (call $tok_cp $in_tb $pos) $DC_BEGIN_MODULE)
      (then
        (when (i32.eq (call $tok_cp $in_tb $pos) $DC_BEGIN_STAGER_MODULE)
          ;; "StageR in s0"
          (call $set_err_short 12 (i64.const 0x6920526567617453) (i64.const 0x3073206e))
          (return (call $finish_with_toks (global.get $err_toks))))
        (when (i32.eqz (call $read_tok_atom $in_tb $pos))
          (call $set_err_short 11 (i64.const 0x6e69207974706d45) (i64.const 0x747570))
          (return (call $finish_with_toks (global.get $err_toks))))
        (set $rout_lo $ret_i64_lo)
        (set $rout_hi $ret_i64_hi)
        (set $after_atom (call $skip_all_comments $in_tb $ret_i32_a))
        (when (i32.ne $after_atom $n)
          ;; "Trailing tok"
          (call $set_err_short 12 (i64.const 0x676e696c69617254) (i64.const 0x6b6f7420))
          (return (call $finish_with_toks (global.get $err_toks))))
        (when (i32.eqz (call $validate_stage1_bytes_routine $rout_lo $rout_hi))
          (return (call $finish_with_toks (global.get $err_toks))))
        (set $caller_tb (call $build_stagel_converter_entry_module $rout_lo $rout_hi))
        (set $caller_mods (call $parse_caller_module_stream $caller_tb 0)))
      (else
        (set $caller_tb (call $tok_slice $in_tb $pos $n))
        (set $caller_mods (call $parse_caller_module_stream $caller_tb 0))
        (when (i32.eqz $caller_mods)
          ;; "Bad SL3 mods"
          (call $set_err_short 12 (i64.const 0x20334c5320646142) (i64.const 0x73646f6d))
          (return (call $finish_with_toks (global.get $err_toks))))))

    (set $dep_list (call $collect_transitive_dep_mods $caller_mods))
    (when (i32.eqz $dep_list)
      (return (call $finish_with_toks (global.get $err_toks))))
    (set $caller_set $ret_i32_b)

    (if (i32.eqz (call $buf_count_i32 $dep_list))
      (then
        (set $any_hdr 0)
        (set $cmn (call $buf_count_i32 $caller_mods))
        (set $cmi 0)
        (block $hchk
          (loop $hlp
            (br_if $hchk (i32.ge_u $cmi $cmn))
            (set $cm_ptr (call $buf_get_i32 $caller_mods $cmi))
            (when
              (i32.or
                (i32.gt_u (call $buf_count_i32 (i32.load offset=24 $cm_ptr)) 0)
                (i32.gt_u (call $buf_count_i32 (i32.load offset=28 $cm_ptr)) 0))
              (set $any_hdr 1)
              (br $hchk))
            (set $cmi (i32.add $cmi 1))
            (br $hlp)))
        (if $any_hdr
          (then
            (set $hdr_mode (call $snapshot_module_path_hdr_mode))
            (when (i32.lt_s $hdr_mode 0)
              (return (call $finish_with_toks (global.get $err_toks))))
            (set $bundled_tb (call $normalize_module_stream_hdr_mode $caller_tb $hdr_mode)))
          (else
            (set $bundled_tb $caller_tb))))
      (else
        (set $hdr_mode (call $snapshot_module_path_hdr_mode))
        (when (i32.lt_s $hdr_mode 0)
          (return (call $finish_with_toks (global.get $err_toks))))
        (set $post_mods (call $absorb_private_graph_helpers $caller_mods $caller_set $dep_list))
        (set $final_mods (call $condense_bundled_mod_sccs $post_mods))
        (set $bundled_tb
          (call $normalize_module_stream_hdr_mode
            (call $render_and_topo_emit_mods $caller_mods $final_mods $caller_tb)
            $hdr_mode))))

    (set $with_kv_tb (call $prepend_stage0_kv_map $bundled_tb))
    (when (i32.eqz $with_kv_tb)
      (return (call $finish_with_toks (global.get $err_toks))))

    (call $finish_with_toks $with_kv_tb))
)
