echo Building 16-bit Research UNIX V4/V5 multi-pass binaries...
cc -c cmp_v5.c vmem.c dctf.c wr_num.c
cc -c graph.c grp_idx.c grp_qry.c p_idx.c
cc p_idx.o graph.o grp_idx.o grp_qry.o dctf.o vmem.o wr_num.o cmp_v5.o
mv a.out dc-idx
cc -c wasm_asm.c wasm_as2.c p_asm.c
cc p_asm.o wasm_asm.o wasm_as2.o dctf.o wr_num.o cmp_v5.o
mv a.out dc-asm
cc -c wr_std.c wr_std2.c wr_parse.c wr_prs2.c wr_prs3.c wr_ext.c wr_xfc.c
cc -c wr_ops.c wr_cal.c wr_exec.c wr_init.c wr_disp.c wr_ckpt.c wr_simd.c wr_sim2.c p_wrun.c
cc p_wrun.o vmem.o wr_std.o wr_std2.o wr_num.o wr_parse.o wr_prs2.o wr_prs3.o wr_ext.o wr_xfc.o wr_ops.o wr_cal.o wr_exec.o wr_init.o wr_disp.o wr_ckpt.o wr_simd.o wr_sim2.o cmp_v5.o
mv a.out dc-wrun
cc -c p_sup.c p_sup2.c
cc p_sup.o p_sup2.o dctf.o wr_num.o cmp_v5.o
mv a.out dc-exec
size dc-idx dc-asm dc-wrun dc-exec
