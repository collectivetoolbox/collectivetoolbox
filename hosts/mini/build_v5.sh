echo Building 16-bit Research UNIX V4/V5 multi-pass binaries...
cc -c cmp_v5.c vmem.c dctf.c wr_num.c
cc -c graph.c grp_idx.c grp_qry.c p_idx.c
cc -o dc-idx p_idx.o graph.o grp_idx.o grp_qry.o dctf.o vmem.o wr_num.o cmp_v5.o
cc -c wasm_asm.c wasm_as2.c p_asm.c
cc -o dc-asm p_asm.o wasm_asm.o wasm_as2.o dctf.o wr_num.o cmp_v5.o
cc -c wr_std.c wr_parse.c wr_ext.c wr_ops.c wr_exec.c wr_init.c wr_simd.c wr_sim2.c p_wrun.c
cc -o dc-wrun p_wrun.o vmem.o wr_std.o wr_num.o wr_parse.o wr_ext.o wr_ops.o wr_exec.o wr_init.o wr_simd.o wr_sim2.o cmp_v5.o
cc -c p_sup.c
cc -o dc-exec p_sup.o dctf.o wr_num.o cmp_v5.o
size dc-idx dc-asm dc-wrun dc-exec
