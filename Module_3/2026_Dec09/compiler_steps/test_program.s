	.build_version macos, 11, 0
	.section	__TEXT,__text,regular,pure_instructions
	.p2align	2
__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayRNtNtCsknDr5v74dwp_5alloc6string6StringECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #16
	.cfi_def_cfa_offset 16
	str	x0, [sp]
	adrp	x9, __RNvXs1i_NtCsaHfKWZq67oM_4core3fmtRNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCsbB8A4SWoHBu_12test_program@PAGE
	add	x9, x9, __RNvXs1i_NtCsaHfKWZq67oM_4core3fmtRNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCsbB8A4SWoHBu_12test_program@PAGEOFF
	str	x9, [sp, #8]
	ldr	q0, [sp]
	str	q0, [x8]
	add	sp, sp, #16
	.cfi_def_cfa_offset 0
	ret
	.cfi_endproc

	.p2align	2
__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayfECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #16
	.cfi_def_cfa_offset 16
	str	x0, [sp]
	adrp	x9, __RNvXs3_NtNtCsaHfKWZq67oM_4core3fmt5floatfNtB7_7Display3fmt@GOTPAGE
	ldr	x9, [x9, __RNvXs3_NtNtCsaHfKWZq67oM_4core3fmt5floatfNtB7_7Display3fmt@GOTPAGEOFF]
	str	x9, [sp, #8]
	ldr	q0, [sp]
	str	q0, [x8]
	add	sp, sp, #16
	.cfi_def_cfa_offset 0
	ret
	.cfi_endproc

	.p2align	2
__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displaylECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #16
	.cfi_def_cfa_offset 16
	str	x0, [sp]
	adrp	x9, __RNvXs9_NtNtNtCsaHfKWZq67oM_4core3fmt3num3implNtB9_7Display3fmt@GOTPAGE
	ldr	x9, [x9, __RNvXs9_NtNtNtCsaHfKWZq67oM_4core3fmt3num3implNtB9_7Display3fmt@GOTPAGEOFF]
	str	x9, [sp, #8]
	ldr	q0, [sp]
	str	q0, [x8]
	add	sp, sp, #16
	.cfi_def_cfa_offset 0
	ret
	.cfi_endproc

	.p2align	2
__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj11_Kj2_ECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	ret
	.cfi_endproc

	.p2align	2
__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj9_Kj1_ECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	ret
	.cfi_endproc

	.p2align	2
__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKja_Kj1_ECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	ret
	.cfi_endproc

	.p2align	2
__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc3vec3VechEECsbB8A4SWoHBu_12test_program:
Lfunc_begin0:
	.cfi_startproc
	.cfi_personality 155, _rust_eh_personality
	.cfi_lsda 16, Lexception0
	sub	sp, sp, #48
	.cfi_def_cfa_offset 48
	stp	x29, x30, [sp, #32]
	add	x29, sp, #32
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	.cfi_remember_state
	str	x0, [sp, #8]
Ltmp3:
	bl	__RNvXsp_NtCsknDr5v74dwp_5alloc3vecINtB5_3VechENtNtNtCsaHfKWZq67oM_4core3ops4drop4Drop4dropCsfAKsZJnqaDj_5gimli
Ltmp4:
	b	LBB6_3
LBB6_1:
Ltmp6:
	ldr	x0, [sp, #8]
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc7raw_vec6RawVechEECsbB8A4SWoHBu_12test_program
Ltmp7:
	b	LBB6_5
LBB6_2:
Ltmp5:
	str	x0, [sp, #16]
	mov	x8, x1
	str	w8, [sp, #24]
	b	LBB6_1
LBB6_3:
	ldr	x0, [sp, #8]
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc7raw_vec6RawVechEECsbB8A4SWoHBu_12test_program
	.cfi_def_cfa wsp, 48
	ldp	x29, x30, [sp, #32]
	add	sp, sp, #48
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
LBB6_4:
	.cfi_restore_state
Ltmp8:
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking16panic_in_cleanup
LBB6_5:
	ldr	x0, [sp, #16]
	bl	__Unwind_Resume
Lfunc_end0:
	.cfi_endproc
	.section	__TEXT,__gcc_except_tab
	.p2align	2, 0x0
GCC_except_table6:
Lexception0:
	.byte	255
	.byte	155
	.uleb128 Lttbase0-Lttbaseref0
Lttbaseref0:
	.byte	1
	.uleb128 Lcst_end0-Lcst_begin0
Lcst_begin0:
	.uleb128 Ltmp3-Lfunc_begin0
	.uleb128 Ltmp4-Ltmp3
	.uleb128 Ltmp5-Lfunc_begin0
	.byte	0
	.uleb128 Ltmp6-Lfunc_begin0
	.uleb128 Ltmp7-Ltmp6
	.uleb128 Ltmp8-Lfunc_begin0
	.byte	1
	.uleb128 Ltmp7-Lfunc_begin0
	.uleb128 Lfunc_end0-Ltmp7
	.byte	0
	.byte	0
Lcst_end0:
	.byte	127
	.byte	0
	.p2align	2, 0x0
Lttbase0:
	.byte	0
	.p2align	2, 0x0

	.section	__TEXT,__text,regular,pure_instructions
	.p2align	2
__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc7raw_vec6RawVechEECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	bl	__RNvXs4_NtCsknDr5v74dwp_5alloc7raw_vecINtB5_6RawVechENtNtNtCsaHfKWZq67oM_4core3ops4drop4Drop4dropCsfAKsZJnqaDj_5gimli
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueNtNtCsknDr5v74dwp_5alloc6string6StringECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc3vec3VechEECsbB8A4SWoHBu_12test_program
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.private_extern	__RINvNtCslElat0oqjV8_3std2rt10lang_startuECsbB8A4SWoHBu_12test_program
	.globl	__RINvNtCslElat0oqjV8_3std2rt10lang_startuECsbB8A4SWoHBu_12test_program
	.p2align	2
__RINvNtCslElat0oqjV8_3std2rt10lang_startuECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #48
	.cfi_def_cfa_offset 48
	stp	x29, x30, [sp, #32]
	add	x29, sp, #32
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	mov	x8, x0
	str	x1, [sp, #8]
	mov	x0, x2
	ldr	x2, [sp, #8]
	str	x0, [sp, #16]
	mov	x4, x3
	ldr	x3, [sp, #16]
	sub	x0, x29, #8
	stur	x8, [x29, #-8]
	adrp	x1, l_anon.e08034fd045f61b7562e395358dca8e1.0@PAGE
	add	x1, x1, l_anon.e08034fd045f61b7562e395358dca8e1.0@PAGEOFF
	bl	__RNvNtCslElat0oqjV8_3std2rt19lang_start_internal
	.cfi_def_cfa wsp, 48
	ldp	x29, x30, [sp, #32]
	add	sp, sp, #48
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RINvNtNtCslElat0oqjV8_3std3sys9backtrace28___rust_begin_short_backtraceFEuuECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	bl	__RNvYFEuINtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCsbB8A4SWoHBu_12test_program
	; InlineAsm Start
	; InlineAsm End
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RINvXs_NvMNtCsknDr5v74dwp_5alloc5sliceSp9to_vec_inhNtB5_10ConvertVec6to_vecNtNtBa_5alloc6GlobalECsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #64
	.cfi_def_cfa_offset 64
	stp	x29, x30, [sp, #48]
	add	x29, sp, #48
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	.cfi_remember_state
	str	x8, [sp, #24]
	str	x0, [sp, #16]
	mov	x0, x1
	stur	x0, [x29, #-16]
	mov	w8, #1
	mov	x2, x8
	mov	x1, x2
	bl	__RNvMs8_NtCsknDr5v74dwp_5alloc7raw_vecNtB5_11RawVecInner16with_capacity_inCsbB8A4SWoHBu_12test_program
	ldr	x8, [sp, #24]
	mov	x9, x1
	ldur	x1, [x29, #-16]
	str	x0, [x8]
	str	x9, [x8, #8]
	str	xzr, [x8, #16]
	subs	x8, x1, #0
	b.hi	LBB11_2
	b	LBB11_1
LBB11_1:
	.cfi_def_cfa wsp, 64
	ldp	x29, x30, [sp, #48]
	add	sp, sp, #64
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
LBB11_2:
	.cfi_restore_state
	ldr	x8, [sp, #24]
	ldr	x8, [x8, #8]
	str	x8, [sp, #8]
	b	LBB11_3
LBB11_3:
	ldur	x4, [x29, #-16]
	ldr	x1, [sp, #8]
	ldr	x0, [sp, #16]
	mov	w8, #1
	mov	x3, x8
	mov	x2, x3
	adrp	x5, l_anon.e08034fd045f61b7562e395358dca8e1.2@PAGE
	add	x5, x5, l_anon.e08034fd045f61b7562e395358dca8e1.2@PAGEOFF
	bl	__RNvNvNtCsaHfKWZq67oM_4core3ptr19copy_nonoverlapping18precondition_checkCsbB8A4SWoHBu_12test_program
	b	LBB11_4
LBB11_4:
	ldr	x1, [sp, #16]
	ldr	x0, [sp, #8]
	ldur	x8, [x29, #-16]
	lsr	x2, x8, #0
	bl	_memcpy
	b	LBB11_5
LBB11_5:
	b	LBB11_6
LBB11_6:
	ldr	x8, [sp, #24]
	ldr	x8, [x8]
	stur	x8, [x29, #-8]
	b	LBB11_7
LBB11_7:
	ldur	x0, [x29, #-16]
	ldur	x1, [x29, #-8]
	adrp	x2, l_anon.e08034fd045f61b7562e395358dca8e1.4@PAGE
	add	x2, x2, l_anon.e08034fd045f61b7562e395358dca8e1.4@PAGEOFF
	bl	__RNvNvMs_NtCsknDr5v74dwp_5alloc3vecINtB6_3VecppE7set_len18precondition_checkCsbB8A4SWoHBu_12test_program
	b	LBB11_8
LBB11_8:
	ldur	x8, [x29, #-16]
	ldr	x9, [sp, #24]
	str	x8, [x9, #16]
	b	LBB11_1
	.cfi_endproc

	.p2align	2
__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0CsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	ldr	x0, [x0]
	bl	__RINvNtNtCslElat0oqjV8_3std3sys9backtrace28___rust_begin_short_backtraceFEuuECsbB8A4SWoHBu_12test_program
	bl	__RNvXsU_NtCslElat0oqjV8_3std7processuNtB5_11Termination6reportCsbB8A4SWoHBu_12test_program
	and	w0, w0, #0xff
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNSNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_once6vtableCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	ldr	x0, [x0]
	bl	__RNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCsbB8A4SWoHBu_12test_program
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.private_extern	__RNvCsbB8A4SWoHBu_12test_program4main
	.globl	__RNvCsbB8A4SWoHBu_12test_program4main
	.p2align	2
__RNvCsbB8A4SWoHBu_12test_program4main:
Lfunc_begin1:
	.cfi_startproc
	.cfi_personality 155, _rust_eh_personality
	.cfi_lsda 16, Lexception1
	sub	sp, sp, #304
	.cfi_def_cfa_offset 304
	stp	x28, x27, [sp, #272]
	stp	x29, x30, [sp, #288]
	add	x29, sp, #288
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	.cfi_offset w27, -24
	.cfi_offset w28, -32
	.cfi_remember_state
	sub	x8, x29, #80
	str	x8, [sp, #56]
	add	x8, sp, #72
	str	x8, [sp, #64]
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.5@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.5@PAGEOFF
	mov	w9, #21
	mov	x1, x9
	bl	__RNvXsK_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringINtNtCsaHfKWZq67oM_4core7convert4FromReE4fromCsbB8A4SWoHBu_12test_program
	ldr	x8, [sp, #64]
	add	x0, sp, #96
	mov	x9, x8
	str	x9, [sp, #96]
	str	x8, [sp, #104]
Ltmp9:
	sub	x8, x29, #136
	bl	__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayRNtNtCsknDr5v74dwp_5alloc6string6StringECsbB8A4SWoHBu_12test_program
Ltmp10:
	b	LBB14_3
LBB14_1:
Ltmp32:
	add	x0, sp, #72
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueNtNtCsknDr5v74dwp_5alloc6string6StringECsbB8A4SWoHBu_12test_program
Ltmp33:
	b	LBB14_17
LBB14_2:
Ltmp31:
	stur	x0, [x29, #-32]
	mov	x8, x1
	stur	w8, [x29, #-24]
	b	LBB14_1
LBB14_3:
Ltmp11:
	sub	x8, x29, #120
	add	x0, sp, #104
	bl	__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayRNtNtCsknDr5v74dwp_5alloc6string6StringECsbB8A4SWoHBu_12test_program
Ltmp12:
	b	LBB14_4
LBB14_4:
	ldur	q0, [x29, #-136]
	add	x1, sp, #112
	str	q0, [sp, #112]
	ldur	q0, [x29, #-120]
	str	q0, [sp, #128]
Ltmp13:
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.6@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.6@PAGEOFF
	bl	__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj11_Kj2_ECsbB8A4SWoHBu_12test_program
	str	x0, [sp, #40]
	str	x1, [sp, #48]
Ltmp14:
	b	LBB14_5
LBB14_5:
Ltmp15:
	ldr	x1, [sp, #48]
	ldr	x0, [sp, #40]
	bl	__RNvNtNtCslElat0oqjV8_3std2io5stdio6__print
Ltmp16:
	b	LBB14_6
LBB14_6:
	mov	w8, #10
	adds	w8, w8, #20
	str	w8, [sp, #36]
	cset	w8, vs
	tbnz	w8, #0, LBB14_8
	b	LBB14_7
LBB14_7:
	ldr	w8, [sp, #36]
	sub	x0, x29, #100
	stur	w8, [x29, #-100]
Ltmp17:
	sub	x8, x29, #80
	bl	__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displaylECsbB8A4SWoHBu_12test_program
Ltmp18:
	b	LBB14_10
LBB14_8:
Ltmp29:
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.8@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.8@PAGEOFF
	bl	__RNvNtNtCsaHfKWZq67oM_4core9panicking11panic_const24panic_const_add_overflow
Ltmp30:
	b	LBB14_9
LBB14_9:
	brk	#0x1
LBB14_10:
	ldr	x8, [sp, #56]
	ldr	q0, [x8]
	sub	x1, x29, #96
	stur	q0, [x29, #-96]
Ltmp19:
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.9@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.9@PAGEOFF
	bl	__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj9_Kj1_ECsbB8A4SWoHBu_12test_program
	str	x0, [sp, #16]
	str	x1, [sp, #24]
Ltmp20:
	b	LBB14_11
LBB14_11:
Ltmp21:
	ldr	x1, [sp, #24]
	ldr	x0, [sp, #16]
	bl	__RNvNtNtCslElat0oqjV8_3std2io5stdio6__print
Ltmp22:
	b	LBB14_12
LBB14_12:
Ltmp23:
	sub	x8, x29, #48
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.10@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.10@PAGEOFF
	bl	__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayfECsbB8A4SWoHBu_12test_program
Ltmp24:
	b	LBB14_13
LBB14_13:
	ldr	x8, [sp, #56]
	ldr	q0, [x8, #32]
	sub	x1, x29, #64
	str	q0, [x8, #16]
Ltmp25:
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.11@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.11@PAGEOFF
	bl	__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKja_Kj1_ECsbB8A4SWoHBu_12test_program
	str	x0, [sp]
	str	x1, [sp, #8]
Ltmp26:
	b	LBB14_14
LBB14_14:
Ltmp27:
	ldr	x1, [sp, #8]
	ldr	x0, [sp]
	bl	__RNvNtNtCslElat0oqjV8_3std2io5stdio6__print
Ltmp28:
	b	LBB14_15
LBB14_15:
	add	x0, sp, #72
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueNtNtCsknDr5v74dwp_5alloc6string6StringECsbB8A4SWoHBu_12test_program
	.cfi_def_cfa wsp, 304
	ldp	x29, x30, [sp, #288]
	ldp	x28, x27, [sp, #272]
	add	sp, sp, #304
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	.cfi_restore w27
	.cfi_restore w28
	ret
LBB14_16:
	.cfi_restore_state
Ltmp34:
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking16panic_in_cleanup
LBB14_17:
	ldur	x0, [x29, #-32]
	bl	__Unwind_Resume
Lfunc_end1:
	.cfi_endproc
	.section	__TEXT,__gcc_except_tab
	.p2align	2, 0x0
GCC_except_table14:
Lexception1:
	.byte	255
	.byte	155
	.uleb128 Lttbase1-Lttbaseref1
Lttbaseref1:
	.byte	1
	.uleb128 Lcst_end1-Lcst_begin1
Lcst_begin1:
	.uleb128 Lfunc_begin1-Lfunc_begin1
	.uleb128 Ltmp9-Lfunc_begin1
	.byte	0
	.byte	0
	.uleb128 Ltmp9-Lfunc_begin1
	.uleb128 Ltmp10-Ltmp9
	.uleb128 Ltmp31-Lfunc_begin1
	.byte	0
	.uleb128 Ltmp32-Lfunc_begin1
	.uleb128 Ltmp33-Ltmp32
	.uleb128 Ltmp34-Lfunc_begin1
	.byte	1
	.uleb128 Ltmp11-Lfunc_begin1
	.uleb128 Ltmp28-Ltmp11
	.uleb128 Ltmp31-Lfunc_begin1
	.byte	0
	.uleb128 Ltmp28-Lfunc_begin1
	.uleb128 Lfunc_end1-Ltmp28
	.byte	0
	.byte	0
Lcst_end1:
	.byte	127
	.byte	0
	.p2align	2, 0x0
Lttbase1:
	.byte	0
	.p2align	2, 0x0

	.section	__TEXT,__text,regular,pure_instructions
	.p2align	2
__RNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPu13is_aligned_toCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x0, [sp]
	str	x1, [sp, #8]
	fmov	d0, x1
	cnt.8b	v0, v0
	uaddlv.8b	h0, v0
	fmov	w8, s0
	subs	w8, w8, #1
	b.eq	LBB15_2
	b	LBB15_1
LBB15_1:
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.12@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.12@PAGEOFF
	mov	w8, #85
	mov	x1, x8
	adrp	x2, l_anon.e08034fd045f61b7562e395358dca8e1.14@PAGE
	add	x2, x2, l_anon.e08034fd045f61b7562e395358dca8e1.14@PAGEOFF
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking9panic_fmt
LBB15_2:
	ldr	x8, [sp]
	ldr	x9, [sp, #8]
	subs	x9, x9, #1
	ands	x8, x8, x9
	cset	w0, eq
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvMs8_NtCsknDr5v74dwp_5alloc7raw_vecNtB5_11RawVecInner16with_capacity_inCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #96
	.cfi_def_cfa_offset 96
	stp	x29, x30, [sp, #80]
	add	x29, sp, #80
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x0, [sp, #24]
	str	x1, [sp, #32]
	mov	x3, x2
	ldr	x2, [sp, #32]
	str	x3, [sp, #40]
	sub	x8, x29, #32
	mov	w9, #0
	and	w1, w9, #0x1
	bl	__RNvMs8_NtCsknDr5v74dwp_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsfAKsZJnqaDj_5gimli
	ldur	x8, [x29, #-32]
	tbnz	w8, #0, LBB16_1
	b	LBB16_2
LBB16_1:
	ldur	x0, [x29, #-24]
	ldur	x1, [x29, #-16]
	bl	__RNvNtCsknDr5v74dwp_5alloc7raw_vec12handle_error
LBB16_2:
	ldr	x8, [sp, #40]
	ldur	x9, [x29, #-24]
	str	x9, [sp, #8]
	ldur	x9, [x29, #-16]
	str	x9, [sp, #16]
	cbz	x8, LBB16_3
	b	LBB16_4
LBB16_3:
	mov	x8, #-1
	stur	x8, [x29, #-8]
	b	LBB16_5
LBB16_4:
	ldr	x8, [sp, #8]
	stur	x8, [x29, #-8]
	b	LBB16_5
LBB16_5:
	ldr	x8, [sp, #24]
	ldur	x9, [x29, #-8]
	add	x9, x9, #0
	subs	x8, x8, x9
	cset	w8, ls
	str	w8, [sp, #4]
	b	LBB16_6
LBB16_6:
	ldr	w0, [sp, #4]
	adrp	x1, l_anon.e08034fd045f61b7562e395358dca8e1.16@PAGE
	add	x1, x1, l_anon.e08034fd045f61b7562e395358dca8e1.16@PAGEOFF
	bl	__RNvNvNtCsaHfKWZq67oM_4core4hint16assert_unchecked18precondition_checkCsbB8A4SWoHBu_12test_program
	b	LBB16_7
LBB16_7:
	ldr	x1, [sp, #16]
	ldr	x0, [sp, #8]
	.cfi_def_cfa wsp, 96
	ldp	x29, x30, [sp, #80]
	add	sp, sp, #96
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvNtCsaHfKWZq67oM_4core10intrinsics9cold_pathCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	ret
	.cfi_endproc

	.p2align	2
__RNvNvMs_NtCsknDr5v74dwp_5alloc3vecINtB6_3VecppE7set_len18precondition_checkCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x2, [sp, #8]
	subs	x8, x0, x1
	b.ls	LBB18_2
	b	LBB18_1
LBB18_1:
	ldr	x3, [sp, #8]
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.17@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.17@PAGEOFF
	mov	w8, #397
	mov	x1, x8
	mov	w8, #0
	and	w2, w8, #0x1
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking18panic_nounwind_fmt
LBB18_2:
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvNvNtCsaHfKWZq67oM_4core3ptr19copy_nonoverlapping18precondition_checkCsbB8A4SWoHBu_12test_program:
Lfunc_begin2:
	.cfi_startproc
	.cfi_personality 155, _rust_eh_personality
	.cfi_lsda 16, Lexception2
	sub	sp, sp, #96
	.cfi_def_cfa_offset 96
	stp	x29, x30, [sp, #80]
	add	x29, sp, #80
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x0, [sp, #24]
	str	x1, [sp, #32]
	str	x2, [sp, #40]
	stur	x3, [x29, #-32]
	stur	x4, [x29, #-24]
	stur	x5, [x29, #-16]
	cbz	x4, LBB19_1
	b	LBB19_2
LBB19_1:
	mov	w8, #1
	sturb	w8, [x29, #-1]
	b	LBB19_3
LBB19_2:
	ldr	x8, [sp, #40]
	subs	x8, x8, #0
	cset	w8, eq
	sturb	w8, [x29, #-1]
	b	LBB19_3
LBB19_3:
	ldur	x1, [x29, #-32]
	ldr	x0, [sp, #24]
	ldurb	w8, [x29, #-1]
	str	w8, [sp, #16]
Ltmp35:
	bl	__RNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPu13is_aligned_toCsbB8A4SWoHBu_12test_program
	str	w0, [sp, #20]
Ltmp36:
	b	LBB19_5
LBB19_4:
Ltmp41:
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking19panic_cannot_unwind
LBB19_5:
	ldr	w8, [sp, #20]
	tbnz	w8, #0, LBB19_7
	b	LBB19_6
LBB19_6:
	b	LBB19_8
LBB19_7:
	ldr	w8, [sp, #16]
	tbnz	w8, #0, LBB19_10
	b	LBB19_9
LBB19_8:
	b	LBB19_12
LBB19_9:
	ldr	x8, [sp, #24]
	cbnz	x8, LBB19_11
	b	LBB19_8
LBB19_10:
	b	LBB19_11
LBB19_11:
Ltmp37:
	ldur	x1, [x29, #-32]
	ldr	x0, [sp, #32]
	bl	__RNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPu13is_aligned_toCsbB8A4SWoHBu_12test_program
	str	w0, [sp, #12]
Ltmp38:
	b	LBB19_13
LBB19_12:
	b	LBB19_20
LBB19_13:
	ldr	w8, [sp, #12]
	tbnz	w8, #0, LBB19_15
	b	LBB19_14
LBB19_14:
	b	LBB19_16
LBB19_15:
	ldurb	w8, [x29, #-1]
	tbnz	w8, #0, LBB19_18
	b	LBB19_17
LBB19_16:
	b	LBB19_12
LBB19_17:
	ldr	x8, [sp, #32]
	cbnz	x8, LBB19_19
	b	LBB19_16
LBB19_18:
	b	LBB19_19
LBB19_19:
Ltmp39:
	ldur	x3, [x29, #-24]
	ldr	x2, [sp, #40]
	ldr	x1, [sp, #32]
	ldr	x0, [sp, #24]
	bl	__RNvNvNtCsaHfKWZq67oM_4core9ub_checks23maybe_is_nonoverlapping7runtimeCsbB8A4SWoHBu_12test_program
	str	w0, [sp, #8]
Ltmp40:
	b	LBB19_21
LBB19_20:
	ldur	x3, [x29, #-16]
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.18@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.18@PAGEOFF
	mov	w8, #567
	mov	x1, x8
	mov	w8, #0
	and	w2, w8, #0x1
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking18panic_nounwind_fmt
LBB19_21:
	ldr	w8, [sp, #8]
	tbnz	w8, #0, LBB19_22
	b	LBB19_20
LBB19_22:
	.cfi_def_cfa wsp, 96
	ldp	x29, x30, [sp, #80]
	add	sp, sp, #96
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
Lfunc_end2:
	.cfi_endproc
	.section	__TEXT,__gcc_except_tab
	.p2align	2, 0x0
GCC_except_table19:
Lexception2:
	.byte	255
	.byte	155
	.uleb128 Lttbase2-Lttbaseref2
Lttbaseref2:
	.byte	1
	.uleb128 Lcst_end2-Lcst_begin2
Lcst_begin2:
	.uleb128 Ltmp35-Lfunc_begin2
	.uleb128 Ltmp40-Ltmp35
	.uleb128 Ltmp41-Lfunc_begin2
	.byte	1
Lcst_end2:
	.byte	127
	.byte	0
	.p2align	2, 0x0
Lttbase2:
	.byte	0
	.p2align	2, 0x0

	.section	__TEXT,__text,regular,pure_instructions
	.p2align	2
__RNvNvNtCsaHfKWZq67oM_4core4hint16assert_unchecked18precondition_checkCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x1, [sp, #8]
	tbnz	w0, #0, LBB20_2
	b	LBB20_1
LBB20_1:
	ldr	x3, [sp, #8]
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.19@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.19@PAGEOFF
	mov	w8, #443
	mov	x1, x8
	mov	w8, #0
	and	w2, w8, #0x1
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking18panic_nounwind_fmt
LBB20_2:
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvNvNtCsaHfKWZq67oM_4core9ub_checks23maybe_is_nonoverlapping7runtimeCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #80
	.cfi_def_cfa_offset 80
	stp	x29, x30, [sp, #64]
	add	x29, sp, #64
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x0, [sp, #16]
	str	x1, [sp, #24]
	umulh	x8, x2, x3
	mul	x9, x2, x3
	str	x9, [sp, #32]
	cbnz	x8, LBB21_2
	b	LBB21_1
LBB21_1:
	ldr	x8, [sp, #16]
	ldr	x9, [sp, #24]
	ldr	x10, [sp, #32]
	stur	x10, [x29, #-16]
	mov	w10, #1
	stur	x10, [x29, #-24]
	ldur	x10, [x29, #-16]
	str	x10, [sp, #8]
	subs	x8, x8, x9
	b.lo	LBB21_4
	b	LBB21_3
LBB21_2:
	adrp	x0, l_anon.e08034fd045f61b7562e395358dca8e1.20@PAGE
	add	x0, x0, l_anon.e08034fd045f61b7562e395358dca8e1.20@PAGEOFF
	mov	w8, #61
	mov	x1, x8
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking14panic_nounwind
LBB21_3:
	ldr	x8, [sp, #16]
	ldr	x9, [sp, #24]
	subs	x8, x8, x9
	stur	x8, [x29, #-8]
	b	LBB21_5
LBB21_4:
	ldr	x8, [sp, #24]
	ldr	x9, [sp, #16]
	subs	x8, x8, x9
	stur	x8, [x29, #-8]
	b	LBB21_5
LBB21_5:
	ldr	x9, [sp, #8]
	ldur	x8, [x29, #-8]
	subs	x8, x8, x9
	cset	w0, hs
	.cfi_def_cfa wsp, 80
	ldp	x29, x30, [sp, #64]
	add	sp, sp, #80
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvXs1i_NtCsaHfKWZq67oM_4core3fmtRNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	ldr	x0, [x0]
	bl	__RNvXsq_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringNtNtCsaHfKWZq67oM_4core3fmt7Display3fmtCsbB8A4SWoHBu_12test_program
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvXsK_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringINtNtCsaHfKWZq67oM_4core7convert4FromReE4fromCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #48
	.cfi_def_cfa_offset 48
	stp	x29, x30, [sp, #32]
	add	x29, sp, #32
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x8, [sp]
	add	x8, sp, #8
	bl	__RINvXs_NvMNtCsknDr5v74dwp_5alloc5sliceSp9to_vec_inhNtB5_10ConvertVec6to_vecNtNtBa_5alloc6GlobalECsbB8A4SWoHBu_12test_program
	ldr	x9, [sp]
	ldur	q0, [sp, #8]
	str	q0, [x9]
	ldr	x8, [sp, #24]
	str	x8, [x9, #16]
	.cfi_def_cfa wsp, 48
	ldp	x29, x30, [sp, #32]
	add	sp, sp, #48
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvXsU_NtCslElat0oqjV8_3std7processuNtB5_11Termination6reportCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	mov	w0, #0
	ret
	.cfi_endproc

	.p2align	2
__RNvXsq_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringNtNtCsaHfKWZq67oM_4core3fmt7Display3fmtCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	mov	x8, x0
	mov	x2, x1
	ldr	x0, [x8, #8]
	ldr	x1, [x8, #16]
	bl	__RNvXsi_NtCsaHfKWZq67oM_4core3fmteNtB5_7Display3fmt
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvYFEuINtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	blr	x0
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCsbB8A4SWoHBu_12test_program:
	.cfi_startproc
	sub	sp, sp, #48
	.cfi_def_cfa_offset 48
	stp	x29, x30, [sp, #32]
	add	x29, sp, #32
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	mov	x8, x0
	add	x0, sp, #16
	str	x8, [sp, #16]
	bl	__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0CsbB8A4SWoHBu_12test_program
	str	w0, [sp, #12]
	b	LBB27_1
LBB27_1:
	ldr	w0, [sp, #12]
	.cfi_def_cfa wsp, 48
	ldp	x29, x30, [sp, #32]
	add	sp, sp, #48
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.globl	_main
	.p2align	2
_main:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	mov	x2, x1
	mov	x8, x0
	sxtw	x1, w8
	adrp	x0, __RNvCsbB8A4SWoHBu_12test_program4main@PAGE
	add	x0, x0, __RNvCsbB8A4SWoHBu_12test_program4main@PAGEOFF
	mov	w3, #0
	bl	__RINvNtCslElat0oqjV8_3std2rt10lang_startuECsbB8A4SWoHBu_12test_program
	ldp	x29, x30, [sp], #16
	ret
	.cfi_endproc

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.e08034fd045f61b7562e395358dca8e1.0:
	.asciz	"\000\000\000\000\000\000\000\000\b\000\000\000\000\000\000\000\b\000\000\000\000\000\000"
	.quad	__RNSNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_once6vtableCsbB8A4SWoHBu_12test_program
	.quad	__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0CsbB8A4SWoHBu_12test_program
	.quad	__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0CsbB8A4SWoHBu_12test_program

	.section	__TEXT,__cstring,cstring_literals
l_anon.e08034fd045f61b7562e395358dca8e1.1:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ptr/mod.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.e08034fd045f61b7562e395358dca8e1.2:
	.quad	l_anon.e08034fd045f61b7562e395358dca8e1.1
	.asciz	"K\000\000\000\000\000\000\000*\002\000\000\005\000\000"

	.section	__TEXT,__cstring,cstring_literals
l_anon.e08034fd045f61b7562e395358dca8e1.3:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.e08034fd045f61b7562e395358dca8e1.4:
	.quad	l_anon.e08034fd045f61b7562e395358dca8e1.3
	.asciz	"L\000\000\000\000\000\000\000]\b\000\000\t\000\000"

	.section	__TEXT,__const
l_anon.e08034fd045f61b7562e395358dca8e1.5:
	.ascii	"This is a test string"

	.section	__TEXT,__cstring,cstring_literals
l_anon.e08034fd045f61b7562e395358dca8e1.6:
	.asciz	"\004x = \300\006, y = \300\001\n"

l_anon.e08034fd045f61b7562e395358dca8e1.7:
	.asciz	"test_program.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.e08034fd045f61b7562e395358dca8e1.8:
	.quad	l_anon.e08034fd045f61b7562e395358dca8e1.7
	.asciz	"\017\000\000\000\000\000\000\000\r\000\000\000\r\000\000"

	.section	__TEXT,__cstring,cstring_literals
l_anon.e08034fd045f61b7562e395358dca8e1.9:
	.asciz	"\004a = \300\001\n"

	.section	__TEXT,__literal4,4byte_literals
	.p2align	2, 0x0
l_anon.e08034fd045f61b7562e395358dca8e1.10:
	.ascii	"V\016I@"

	.section	__TEXT,__cstring,cstring_literals
l_anon.e08034fd045f61b7562e395358dca8e1.11:
	.asciz	"\005PI = \300\001\n"

	.section	__TEXT,__const
l_anon.e08034fd045f61b7562e395358dca8e1.12:
	.ascii	"is_aligned_to: align is not a power-of-two"

	.section	__TEXT,__cstring,cstring_literals
l_anon.e08034fd045f61b7562e395358dca8e1.13:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ptr/const_ptr.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.e08034fd045f61b7562e395358dca8e1.14:
	.quad	l_anon.e08034fd045f61b7562e395358dca8e1.13
	.asciz	"Q\000\000\000\000\000\000\000N\005\000\000\r\000\000"

	.section	__TEXT,__cstring,cstring_literals
l_anon.e08034fd045f61b7562e395358dca8e1.15:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/raw_vec/mod.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.e08034fd045f61b7562e395358dca8e1.16:
	.quad	l_anon.e08034fd045f61b7562e395358dca8e1.15
	.asciz	"P\000\000\000\000\000\000\000\312\001\000\000\025\000\000"

	.section	__TEXT,__const
l_anon.e08034fd045f61b7562e395358dca8e1.17:
	.ascii	"unsafe precondition(s) violated: Vec::set_len requires that new_len <= capacity()\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

l_anon.e08034fd045f61b7562e395358dca8e1.18:
	.ascii	"unsafe precondition(s) violated: ptr::copy_nonoverlapping requires that both pointer arguments are aligned and non-null and the specified memory ranges do not overlap\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

l_anon.e08034fd045f61b7562e395358dca8e1.19:
	.ascii	"unsafe precondition(s) violated: hint::assert_unchecked must never be called when the condition is false\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

l_anon.e08034fd045f61b7562e395358dca8e1.20:
	.ascii	"is_nonoverlapping: `size_of::<T>() * count` overflows a usize"

.subsections_via_symbols
