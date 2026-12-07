/* SPDX-License-Identifier: AGPL-3.0-or-later */
/*
 * This file is part of Collective Toolbox, a database and document workspace and utilities.
 * Copyright (C) 2026 Collective Toolbox Developers
 * Contact: info@collectivetoolbox.com
 *
 * This program is free software: you can redistribute it and/or modify it under
 * the terms of the GNU Affero General Public License as published by the Free
 * Software Foundation, either version 3 of the License, or (at your option) any
 * later version.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT ANY
 * WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
 * A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License along
 * with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

/*
 * 32-bit PowerPC Mach-O entry stub, SVR4 `setjmp`/`longjmp`, and
 * PowerOpen-to-SVR4 callback trampolines for Mac OS X 10.4+ (`mac-ppc`).
 */

    .section .text.start,"ax",@progbits
    .globl start
    .globl _start
    .type start,@function
    .type _start,@function
    .p2align 2
start:
_start:
    .cfi_startproc
    .cfi_undefined lr
    mr 3, 1
    clrrwi 1, 1, 4
    addi 1, 1, -64
    li 0, 0
    stw 0, 0(1)
    mtlr 0
    bl __ctb_darwin_start@PLT
    trap
    .cfi_endproc

/*
 * SVR4 PowerPC `setjmp` / `_setjmp` / `sigsetjmp` / `longjmp` / `_longjmp` / `siglongjmp`.
 *
 * Layout inside `jmp_buf` (aligned up to 8 bytes via `r11 = (r3 + 7) & ~7`
 * so `stfd`/`lfd` never fault on 4-byte-aligned buffers):
 *   0(r11):   saved r1 (SP)
 *   4(r11):   saved r2
 *   8(r11):   saved LR
 *   12(r11):  saved CR
 *   16(r11):  r14..r31 (18 * 4 = 72 bytes)
 *   88(r11):  savesigs flag (4 bytes)
 *   92(r11):  saved sigset_t (4 bytes)
 *   96(r11):  f14..f31 (18 * 8 = 144 bytes, ends at 240)
 */
    .section .text.ctb_ppc_setjmp,"ax",@progbits
    .globl _setjmp
    .type _setjmp,@function
    .p2align 2
_setjmp:
    li 4, 0
    b sigsetjmp

    .globl setjmp
    .type setjmp,@function
    .p2align 2
setjmp:
    li 4, 1
    /* fallthrough to sigsetjmp */

    .globl sigsetjmp
    .type sigsetjmp,@function
    .p2align 2
sigsetjmp:
    addi 11, 3, 7
    clrrwi 11, 11, 3
    stw 1, 0(11)
    stw 2, 4(11)
    mflr 0
    stw 0, 8(11)
    mfcr 0
    stw 0, 12(11)
    stmw 14, 16(11)
    stw 4, 88(11)
    stfd 14, 96(11)
    stfd 15, 104(11)
    stfd 16, 112(11)
    stfd 17, 120(11)
    stfd 18, 128(11)
    stfd 19, 136(11)
    stfd 20, 144(11)
    stfd 21, 152(11)
    stfd 22, 160(11)
    stfd 23, 168(11)
    stfd 24, 176(11)
    stfd 25, 184(11)
    stfd 26, 192(11)
    stfd 27, 200(11)
    stfd 28, 208(11)
    stfd 29, 216(11)
    stfd 30, 224(11)
    stfd 31, 232(11)
    cmpwi 4, 0
    beq 1f
    stwu 1, -16(1)
    stw 11, 8(1)
    addi 3, 11, 92
    bl __ctb_ppc_save_sigmask@PLT
    lwz 11, 8(1)
    lwz 0, 8(11)
    mtlr 0
    addi 1, 1, 16
1:
    li 3, 0
    blr

    .globl _longjmp
    .type _longjmp,@function
    .p2align 2
_longjmp:
    addi 11, 3, 7
    clrrwi 11, 11, 3
    cmpwi 4, 0
    bne 2f
    li 4, 1
2:
    lfd 14, 96(11)
    lfd 15, 104(11)
    lfd 16, 112(11)
    lfd 17, 120(11)
    lfd 18, 128(11)
    lfd 19, 136(11)
    lfd 20, 144(11)
    lfd 21, 152(11)
    lfd 22, 160(11)
    lfd 23, 168(11)
    lfd 24, 176(11)
    lfd 25, 184(11)
    lfd 26, 192(11)
    lfd 27, 200(11)
    lfd 28, 208(11)
    lfd 29, 216(11)
    lfd 30, 224(11)
    lfd 31, 232(11)
    lmw 14, 16(11)
    lwz 0, 12(11)
    mtcrf 0xff, 0
    lwz 0, 8(11)
    mtlr 0
    lwz 2, 4(11)
    lwz 1, 0(11)
    mr 3, 4
    blr

    .globl longjmp
    .globl siglongjmp
    .type longjmp,@function
    .type siglongjmp,@function
    .p2align 2
longjmp:
siglongjmp:
    addi 11, 3, 7
    clrrwi 11, 11, 3
    lwz 0, 88(11)
    cmpwi 0, 0
    beq _longjmp
    stwu 1, -32(1)
    stw 3, 16(1)
    stw 4, 20(1)
    addi 3, 11, 92
    bl __ctb_ppc_restore_sigmask@PLT
    lwz 3, 16(1)
    lwz 4, 20(1)
    addi 1, 1, 32
    b _longjmp

/*
 * PowerOpen -> SVR4 callback entry trampolines invoked by Darwin's libSystem.
 * Darwin callers reserve a PowerOpen linkage area (`LR` at `8(sp)`, saved `CR`
 * at `4(sp)`). Each trampoline saves `LR` at `8(caller_sp)` and allocates a
 * 32-byte frame so the SVR4 C target can safely save its own `LR` at `4(sp)`.
 */
#define CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(tramp_name, target_fn) \
    .section .text.tramp_name,"ax",@progbits ; \
    .globl tramp_name ; \
    .type tramp_name,@function ; \
    .p2align 2 ; \
tramp_name: ; \
    .cfi_startproc ; \
    .cfi_undefined lr ; \
    mflr 0 ; \
    stw 0, 8(1) ; \
    stwu 1, -32(1) ; \
    stw 13, 20(1) ; \
    bl target_fn@PLT ; \
    lwz 13, 20(1) ; \
    addi 1, 1, 32 ; \
    lwz 0, 8(1) ; \
    mtlr 0 ; \
    blr ; \
    .cfi_endproc

CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(__ctb_ppc_pthread_trampoline, __ctb_ppc_pthread_run)
CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(__ctb_ppc_once_trampoline, __ctb_ppc_once_run)
CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(__ctb_ppc_atfork_prepare_trampoline, __ctb_ppc_atfork_prepare_run)
CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(__ctb_ppc_atfork_parent_trampoline, __ctb_ppc_atfork_parent_run)
CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(__ctb_ppc_atfork_child_trampoline, __ctb_ppc_atfork_child_run)
CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(__ctb_ppc_cxa_atexit_trampoline, __ctb_ppc_cxa_atexit_run)
CTB_PPC_DARWIN_TO_SVR4_TRAMPOLINE(__ctb_ppc_signal_trampoline, __ctb_ppc_signal_run)

/*
 * Indexed TSD destructor trampolines (`pthread_key_create` passes `void *value`
 * in `r3`, without the `pthread_key_t` index; each slot passes its slot index
 * in `r4` to `__ctb_ppc_tsd_dtor_run(value, slot_idx)`).
 */
#define CTB_PPC_TSD_SLOT(idx) \
    .section .text.__ctb_ppc_tsd_tramp_##idx,"ax",@progbits ; \
    .globl __ctb_ppc_tsd_tramp_##idx ; \
    .type __ctb_ppc_tsd_tramp_##idx,@function ; \
    .p2align 2 ; \
__ctb_ppc_tsd_tramp_##idx: ; \
    .cfi_startproc ; \
    .cfi_undefined lr ; \
    mflr 0 ; \
    stw 0, 8(1) ; \
    stwu 1, -32(1) ; \
    stw 13, 20(1) ; \
    li 4, idx ; \
    bl __ctb_ppc_tsd_dtor_run@PLT ; \
    lwz 13, 20(1) ; \
    addi 1, 1, 32 ; \
    lwz 0, 8(1) ; \
    mtlr 0 ; \
    blr ; \
    .cfi_endproc

CTB_PPC_TSD_SLOT(0)
CTB_PPC_TSD_SLOT(1)
CTB_PPC_TSD_SLOT(2)
CTB_PPC_TSD_SLOT(3)
CTB_PPC_TSD_SLOT(4)
CTB_PPC_TSD_SLOT(5)
CTB_PPC_TSD_SLOT(6)
CTB_PPC_TSD_SLOT(7)
CTB_PPC_TSD_SLOT(8)
CTB_PPC_TSD_SLOT(9)
CTB_PPC_TSD_SLOT(10)
CTB_PPC_TSD_SLOT(11)
CTB_PPC_TSD_SLOT(12)
CTB_PPC_TSD_SLOT(13)
CTB_PPC_TSD_SLOT(14)
CTB_PPC_TSD_SLOT(15)
CTB_PPC_TSD_SLOT(16)
CTB_PPC_TSD_SLOT(17)
CTB_PPC_TSD_SLOT(18)
CTB_PPC_TSD_SLOT(19)
CTB_PPC_TSD_SLOT(20)
CTB_PPC_TSD_SLOT(21)
CTB_PPC_TSD_SLOT(22)
CTB_PPC_TSD_SLOT(23)
CTB_PPC_TSD_SLOT(24)
CTB_PPC_TSD_SLOT(25)
CTB_PPC_TSD_SLOT(26)
CTB_PPC_TSD_SLOT(27)
CTB_PPC_TSD_SLOT(28)
CTB_PPC_TSD_SLOT(29)
CTB_PPC_TSD_SLOT(30)
CTB_PPC_TSD_SLOT(31)
CTB_PPC_TSD_SLOT(32)
CTB_PPC_TSD_SLOT(33)
CTB_PPC_TSD_SLOT(34)
CTB_PPC_TSD_SLOT(35)
CTB_PPC_TSD_SLOT(36)
CTB_PPC_TSD_SLOT(37)
CTB_PPC_TSD_SLOT(38)
CTB_PPC_TSD_SLOT(39)
CTB_PPC_TSD_SLOT(40)
CTB_PPC_TSD_SLOT(41)
CTB_PPC_TSD_SLOT(42)
CTB_PPC_TSD_SLOT(43)
CTB_PPC_TSD_SLOT(44)
CTB_PPC_TSD_SLOT(45)
CTB_PPC_TSD_SLOT(46)
CTB_PPC_TSD_SLOT(47)
CTB_PPC_TSD_SLOT(48)
CTB_PPC_TSD_SLOT(49)
CTB_PPC_TSD_SLOT(50)
CTB_PPC_TSD_SLOT(51)
CTB_PPC_TSD_SLOT(52)
CTB_PPC_TSD_SLOT(53)
CTB_PPC_TSD_SLOT(54)
CTB_PPC_TSD_SLOT(55)
CTB_PPC_TSD_SLOT(56)
CTB_PPC_TSD_SLOT(57)
CTB_PPC_TSD_SLOT(58)
CTB_PPC_TSD_SLOT(59)
CTB_PPC_TSD_SLOT(60)
CTB_PPC_TSD_SLOT(61)
CTB_PPC_TSD_SLOT(62)
CTB_PPC_TSD_SLOT(63)
