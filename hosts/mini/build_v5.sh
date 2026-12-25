echo Building 16-bit Research UNIX V4/V5 multi-pass binaries...
cc -c cmp_v5.c wr_num.c vmem.c dctf.c dctf_m.c
cc -c grp_rd.c graph.c grp_idx.c grp_rsr.c grp_qry.c
cc -c p_idx.c p_qry.c p_xwm.c
cc p_idx.o grp_rd.o graph.o grp_idx.o dctf.o vmem.o wr_num.o cmp_v5.o
mv a.out dc-idx
cc p_qry.o grp_rd.o grp_qry.o dctf.o dctf_m.o vmem.o wr_num.o cmp_v5.o
mv a.out dc-qry
cc p_xwm.o grp_rd.o grp_rsr.o dctf.o vmem.o wr_num.o cmp_v5.o
mv a.out dc-xwm
cc -c wasm_asm.c wasm_as2.c p_asm.c
cc p_asm.o wasm_asm.o wasm_as2.o dctf.o dctf_m.o wr_num.o cmp_v5.o
mv a.out dc-asm
cc -c wr_parse.c wr_prs2.c wr_prs3.c wr_stk.c wr_init.c wr_ini2.c wr_ckpt.c wr_mckp.c wr_msav.c
cc -c wr_ext.c wr_xfc.c wr_ops.c wr_cal.c wr_exec.c wr_disp.c wr_simd.c wr_sim2.c
cc -c p_wini.c p_wrun.c p_wxop.c
cc p_wini.o wr_parse.o wr_prs2.o wr_prs3.o wr_stk.o wr_init.o wr_ini2.o wr_ckpt.o wr_mckp.o wr_msav.o vmem.o wr_num.o cmp_v5.o
mv a.out dc-wini
cc p_wrun.o wr_parse.o wr_stk.o wr_init.o wr_ckpt.o wr_mckp.o wr_ext.o wr_ops.o wr_cal.o wr_exec.o wr_disp.o vmem.o wr_num.o cmp_v5.o
mv a.out dc-wrun
cc p_wxop.o wr_parse.o wr_stk.o wr_init.o wr_ckpt.o wr_mckp.o wr_xfc.o wr_simd.o wr_sim2.o vmem.o wr_num.o cmp_v5.o
mv a.out dc-wxop
cc -c p_sup.c p_sup2.c
cc -n p_sup.o p_sup2.o dctf.o dctf_m.o wr_num.o cmp_v5.o
mv a.out dc-exec
size dc-idx dc-qry dc-xwm dc-asm dc-wini dc-wrun dc-wxop dc-exec
