	.build_version macos, 11, 0
	.section	__TEXT,__text,regular,pure_instructions
	.p2align	2
__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayQNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	sub	sp, sp, #16
	.cfi_def_cfa_offset 16
	str	x0, [sp]
	adrp	x9, __RNvXs1j_NtCsaHfKWZq67oM_4core3fmtQNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes@PAGE
	add	x9, x9, __RNvXs1j_NtCsaHfKWZq67oM_4core3fmtQNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes@PAGEOFF
	str	x9, [sp, #8]
	ldr	q0, [sp]
	str	q0, [x8]
	add	sp, sp, #16
	.cfi_def_cfa_offset 0
	ret
	.cfi_endproc

	.p2align	2
__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayRNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	sub	sp, sp, #16
	.cfi_def_cfa_offset 16
	str	x0, [sp]
	adrp	x9, __RNvXs1i_NtCsaHfKWZq67oM_4core3fmtRNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes@PAGE
	add	x9, x9, __RNvXs1i_NtCsaHfKWZq67oM_4core3fmtRNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes@PAGEOFF
	str	x9, [sp, #8]
	ldr	q0, [sp]
	str	q0, [x8]
	add	sp, sp, #16
	.cfi_def_cfa_offset 0
	ret
	.cfi_endproc

	.p2align	2
__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj4_Kj1_ECs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	ret
	.cfi_endproc

	.p2align	2
__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj7_Kj2_ECs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	ret
	.cfi_endproc

	.p2align	2
__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc3vec3VechEECs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
Ltmp2:
	bl	__RNvXsp_NtCsknDr5v74dwp_5alloc3vecINtB5_3VechENtNtNtCsaHfKWZq67oM_4core3ops4drop4Drop4dropCsfAKsZJnqaDj_5gimli
Ltmp3:
	b	LBB4_3
LBB4_1:
Ltmp5:
	ldr	x0, [sp, #8]
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc7raw_vec6RawVechEECs8GfL1Xlt9sI_21_01_variable_lifetimes
Ltmp6:
	b	LBB4_5
LBB4_2:
Ltmp4:
	str	x0, [sp, #16]
	mov	x8, x1
	str	w8, [sp, #24]
	b	LBB4_1
LBB4_3:
	ldr	x0, [sp, #8]
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc7raw_vec6RawVechEECs8GfL1Xlt9sI_21_01_variable_lifetimes
	.cfi_def_cfa wsp, 48
	ldp	x29, x30, [sp, #32]
	add	sp, sp, #48
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
LBB4_4:
	.cfi_restore_state
Ltmp7:
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking16panic_in_cleanup
LBB4_5:
	ldr	x0, [sp, #16]
	bl	__Unwind_Resume
Lfunc_end0:
	.cfi_endproc
	.section	__TEXT,__gcc_except_tab
	.p2align	2, 0x0
GCC_except_table4:
Lexception0:
	.byte	255
	.byte	155
	.uleb128 Lttbase0-Lttbaseref0
Lttbaseref0:
	.byte	1
	.uleb128 Lcst_end0-Lcst_begin0
Lcst_begin0:
	.uleb128 Ltmp2-Lfunc_begin0
	.uleb128 Ltmp3-Ltmp2
	.uleb128 Ltmp4-Lfunc_begin0
	.byte	0
	.uleb128 Ltmp5-Lfunc_begin0
	.uleb128 Ltmp6-Ltmp5
	.uleb128 Ltmp7-Lfunc_begin0
	.byte	1
	.uleb128 Ltmp6-Lfunc_begin0
	.uleb128 Lfunc_end0-Ltmp6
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
__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc7raw_vec6RawVechEECs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueINtNtCsknDr5v74dwp_5alloc3vec3VechEECs8GfL1Xlt9sI_21_01_variable_lifetimes
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.private_extern	__RINvNtCslElat0oqjV8_3std2rt10lang_startuECs8GfL1Xlt9sI_21_01_variable_lifetimes
	.globl	__RINvNtCslElat0oqjV8_3std2rt10lang_startuECs8GfL1Xlt9sI_21_01_variable_lifetimes
	.p2align	2
__RINvNtCslElat0oqjV8_3std2rt10lang_startuECs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	adrp	x1, l_anon.1ab3f322853b693e282cbc3758959682.0@PAGE
	add	x1, x1, l_anon.1ab3f322853b693e282cbc3758959682.0@PAGEOFF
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
__RINvNtNtCslElat0oqjV8_3std3sys9backtrace28___rust_begin_short_backtraceFEuuECs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	bl	__RNvYFEuINtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCs8GfL1Xlt9sI_21_01_variable_lifetimes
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
__RINvXs_NvMNtCsknDr5v74dwp_5alloc5sliceSp9to_vec_inhNtB5_10ConvertVec6to_vecNtNtBa_5alloc6GlobalECs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	bl	__RNvMs8_NtCsknDr5v74dwp_5alloc7raw_vecNtB5_11RawVecInner16with_capacity_inCs8GfL1Xlt9sI_21_01_variable_lifetimes
	ldr	x8, [sp, #24]
	mov	x9, x1
	ldur	x1, [x29, #-16]
	str	x0, [x8]
	str	x9, [x8, #8]
	str	xzr, [x8, #16]
	subs	x8, x1, #0
	b.hi	LBB9_2
	b	LBB9_1
LBB9_1:
	.cfi_def_cfa wsp, 64
	ldp	x29, x30, [sp, #48]
	add	sp, sp, #64
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
LBB9_2:
	.cfi_restore_state
	ldr	x8, [sp, #24]
	ldr	x8, [x8, #8]
	str	x8, [sp, #8]
	b	LBB9_3
LBB9_3:
	ldur	x4, [x29, #-16]
	ldr	x1, [sp, #8]
	ldr	x0, [sp, #16]
	mov	w8, #1
	mov	x3, x8
	mov	x2, x3
	adrp	x5, l_anon.1ab3f322853b693e282cbc3758959682.2@PAGE
	add	x5, x5, l_anon.1ab3f322853b693e282cbc3758959682.2@PAGEOFF
	bl	__RNvNvNtCsaHfKWZq67oM_4core3ptr19copy_nonoverlapping18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes
	b	LBB9_4
LBB9_4:
	ldr	x1, [sp, #16]
	ldr	x0, [sp, #8]
	ldur	x8, [x29, #-16]
	lsr	x2, x8, #0
	bl	_memcpy
	b	LBB9_5
LBB9_5:
	b	LBB9_6
LBB9_6:
	ldr	x8, [sp, #24]
	ldr	x8, [x8]
	stur	x8, [x29, #-8]
	b	LBB9_7
LBB9_7:
	ldur	x0, [x29, #-16]
	ldur	x1, [x29, #-8]
	adrp	x2, l_anon.1ab3f322853b693e282cbc3758959682.4@PAGE
	add	x2, x2, l_anon.1ab3f322853b693e282cbc3758959682.4@PAGEOFF
	bl	__RNvNvMs_NtCsknDr5v74dwp_5alloc3vecINtB6_3VecppE7set_len18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes
	b	LBB9_8
LBB9_8:
	ldur	x8, [x29, #-16]
	ldr	x9, [sp, #24]
	str	x8, [x9, #16]
	b	LBB9_1
	.cfi_endproc

	.p2align	2
__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0Cs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	ldr	x0, [x0]
	bl	__RINvNtNtCslElat0oqjV8_3std3sys9backtrace28___rust_begin_short_backtraceFEuuECs8GfL1Xlt9sI_21_01_variable_lifetimes
	bl	__RNvXsU_NtCslElat0oqjV8_3std7processuNtB5_11Termination6reportCs8GfL1Xlt9sI_21_01_variable_lifetimes
	and	w0, w0, #0xff
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNSNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_once6vtableCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	ldr	x0, [x0]
	bl	__RNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCs8GfL1Xlt9sI_21_01_variable_lifetimes
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.private_extern	__RNvCs8GfL1Xlt9sI_21_01_variable_lifetimes4main
	.globl	__RNvCs8GfL1Xlt9sI_21_01_variable_lifetimes4main
	.p2align	2
__RNvCs8GfL1Xlt9sI_21_01_variable_lifetimes4main:
Lfunc_begin1:
	.cfi_startproc
	.cfi_personality 155, _rust_eh_personality
	.cfi_lsda 16, Lexception1
	sub	sp, sp, #224
	.cfi_def_cfa_offset 224
	stp	x29, x30, [sp, #208]
	add	x29, sp, #208
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	.cfi_remember_state
	add	x8, sp, #40
	str	x8, [sp, #32]
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.5@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.5@PAGEOFF
	mov	w9, #5
	mov	x1, x9
	bl	__RNvXsK_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringINtNtCsaHfKWZq67oM_4core7convert4FromReE4fromCs8GfL1Xlt9sI_21_01_variable_lifetimes
	ldr	x8, [sp, #32]
	add	x0, sp, #64
	mov	x9, x8
	str	x9, [sp, #64]
	str	x8, [sp, #72]
Ltmp8:
	sub	x8, x29, #88
	bl	__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayRNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes
Ltmp9:
	b	LBB12_3
LBB12_1:
Ltmp25:
	add	x0, sp, #40
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes
Ltmp26:
	b	LBB12_12
LBB12_2:
Ltmp24:
	stur	x0, [x29, #-16]
	mov	x8, x1
	stur	w8, [x29, #-8]
	b	LBB12_1
LBB12_3:
Ltmp10:
	sub	x8, x29, #72
	add	x0, sp, #72
	bl	__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayRNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes
Ltmp11:
	b	LBB12_4
LBB12_4:
	ldur	q0, [x29, #-88]
	add	x1, sp, #80
	str	q0, [sp, #80]
	ldur	q0, [x29, #-72]
	str	q0, [sp, #96]
Ltmp12:
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.6@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.6@PAGEOFF
	bl	__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj7_Kj2_ECs8GfL1Xlt9sI_21_01_variable_lifetimes
	str	x0, [sp, #16]
	str	x1, [sp, #24]
Ltmp13:
	b	LBB12_5
LBB12_5:
Ltmp14:
	ldr	x1, [sp, #24]
	ldr	x0, [sp, #16]
	bl	__RNvNtNtCslElat0oqjV8_3std2io5stdio6__print
Ltmp15:
	b	LBB12_6
LBB12_6:
	add	x8, sp, #40
	stur	x8, [x29, #-56]
	ldur	x0, [x29, #-56]
Ltmp16:
	adrp	x1, l_anon.1ab3f322853b693e282cbc3758959682.7@PAGE
	add	x1, x1, l_anon.1ab3f322853b693e282cbc3758959682.7@PAGEOFF
	mov	w8, #6
	mov	x2, x8
	bl	__RNvMNtCsknDr5v74dwp_5alloc6stringNtB2_6String8push_strCs8GfL1Xlt9sI_21_01_variable_lifetimes
Ltmp17:
	b	LBB12_7
LBB12_7:
Ltmp18:
	sub	x8, x29, #32
	sub	x0, x29, #56
	bl	__RINvMNtNtCsaHfKWZq67oM_4core3fmt2rtNtB3_8Argument11new_displayQNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes
Ltmp19:
	b	LBB12_8
LBB12_8:
	ldur	q0, [x29, #-32]
	sub	x1, x29, #48
	stur	q0, [x29, #-48]
Ltmp20:
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.8@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.8@PAGEOFF
	bl	__RINvMs2_NtCsaHfKWZq67oM_4core3fmtNtB6_9Arguments3newKj4_Kj1_ECs8GfL1Xlt9sI_21_01_variable_lifetimes
	str	x0, [sp]
	str	x1, [sp, #8]
Ltmp21:
	b	LBB12_9
LBB12_9:
Ltmp22:
	ldr	x1, [sp, #8]
	ldr	x0, [sp]
	bl	__RNvNtNtCslElat0oqjV8_3std2io5stdio6__print
Ltmp23:
	b	LBB12_10
LBB12_10:
	add	x0, sp, #40
	bl	__RINvNtCsaHfKWZq67oM_4core3ptr9drop_glueNtNtCsknDr5v74dwp_5alloc6string6StringECs8GfL1Xlt9sI_21_01_variable_lifetimes
	.cfi_def_cfa wsp, 224
	ldp	x29, x30, [sp, #208]
	add	sp, sp, #224
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
LBB12_11:
	.cfi_restore_state
Ltmp27:
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking16panic_in_cleanup
LBB12_12:
	ldur	x0, [x29, #-16]
	bl	__Unwind_Resume
Lfunc_end1:
	.cfi_endproc
	.section	__TEXT,__gcc_except_tab
	.p2align	2, 0x0
GCC_except_table12:
Lexception1:
	.byte	255
	.byte	155
	.uleb128 Lttbase1-Lttbaseref1
Lttbaseref1:
	.byte	1
	.uleb128 Lcst_end1-Lcst_begin1
Lcst_begin1:
	.uleb128 Lfunc_begin1-Lfunc_begin1
	.uleb128 Ltmp8-Lfunc_begin1
	.byte	0
	.byte	0
	.uleb128 Ltmp8-Lfunc_begin1
	.uleb128 Ltmp9-Ltmp8
	.uleb128 Ltmp24-Lfunc_begin1
	.byte	0
	.uleb128 Ltmp25-Lfunc_begin1
	.uleb128 Ltmp26-Ltmp25
	.uleb128 Ltmp27-Lfunc_begin1
	.byte	1
	.uleb128 Ltmp10-Lfunc_begin1
	.uleb128 Ltmp23-Ltmp10
	.uleb128 Ltmp24-Lfunc_begin1
	.byte	0
	.uleb128 Ltmp23-Lfunc_begin1
	.uleb128 Lfunc_end1-Ltmp23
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
__RNvMNtCsknDr5v74dwp_5alloc6stringNtB2_6String8push_strCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	sub	sp, sp, #80
	.cfi_def_cfa_offset 80
	stp	x29, x30, [sp, #64]
	add	x29, sp, #64
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x0, [sp, #24]
	stur	x1, [x29, #-24]
	add	x8, x1, x2
	stur	x8, [x29, #-16]
	ldur	x8, [x29, #-24]
	str	x8, [sp, #32]
	ldur	x0, [x29, #-16]
	str	x0, [sp, #16]
	ldur	x1, [x29, #-24]
	str	x1, [sp, #8]
	adrp	x2, l_anon.1ab3f322853b693e282cbc3758959682.13@PAGE
	add	x2, x2, l_anon.1ab3f322853b693e282cbc3758959682.13@PAGEOFF
	bl	__RNvNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPp20offset_from_unsigned18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes
	ldr	x9, [sp, #8]
	ldr	x8, [sp, #16]
	ldr	x0, [sp, #32]
	subs	x8, x8, x9
	stur	x8, [x29, #-8]
	ldur	x3, [x29, #-8]
	mov	w8, #1
	mov	x2, x8
	mov	x1, x2
	adrp	x4, l_anon.1ab3f322853b693e282cbc3758959682.16@PAGE
	add	x4, x4, l_anon.1ab3f322853b693e282cbc3758959682.16@PAGEOFF
	bl	__RNvNvNtNtCsaHfKWZq67oM_4core5slice3raw14from_raw_parts18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes
	ldr	x0, [sp, #24]
	ldr	x1, [sp, #32]
	ldur	x2, [x29, #-8]
	bl	__RNvMs_NtCsknDr5v74dwp_5alloc3vecINtB4_3VechE15append_elementsCs8GfL1Xlt9sI_21_01_variable_lifetimes
	.cfi_def_cfa wsp, 80
	ldp	x29, x30, [sp, #64]
	add	sp, sp, #80
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPu13is_aligned_toCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	b.eq	LBB14_2
	b	LBB14_1
LBB14_1:
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.9@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.9@PAGEOFF
	mov	w8, #85
	mov	x1, x8
	adrp	x2, l_anon.1ab3f322853b693e282cbc3758959682.11@PAGE
	add	x2, x2, l_anon.1ab3f322853b693e282cbc3758959682.11@PAGEOFF
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking9panic_fmt
LBB14_2:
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
__RNvMs8_NtCsknDr5v74dwp_5alloc7raw_vecNtB5_11RawVecInner16with_capacity_inCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	tbnz	w8, #0, LBB15_1
	b	LBB15_2
LBB15_1:
	ldur	x0, [x29, #-24]
	ldur	x1, [x29, #-16]
	bl	__RNvNtCsknDr5v74dwp_5alloc7raw_vec12handle_error
LBB15_2:
	ldr	x8, [sp, #40]
	ldur	x9, [x29, #-24]
	str	x9, [sp, #8]
	ldur	x9, [x29, #-16]
	str	x9, [sp, #16]
	cbz	x8, LBB15_3
	b	LBB15_4
LBB15_3:
	mov	x8, #-1
	stur	x8, [x29, #-8]
	b	LBB15_5
LBB15_4:
	ldr	x8, [sp, #8]
	stur	x8, [x29, #-8]
	b	LBB15_5
LBB15_5:
	ldr	x8, [sp, #24]
	ldur	x9, [x29, #-8]
	add	x9, x9, #0
	subs	x8, x8, x9
	cset	w8, ls
	str	w8, [sp, #4]
	b	LBB15_6
LBB15_6:
	ldr	w0, [sp, #4]
	adrp	x1, l_anon.1ab3f322853b693e282cbc3758959682.18@PAGE
	add	x1, x1, l_anon.1ab3f322853b693e282cbc3758959682.18@PAGEOFF
	bl	__RNvNvNtCsaHfKWZq67oM_4core4hint16assert_unchecked18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes
	b	LBB15_7
LBB15_7:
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
__RNvMs_NtCsknDr5v74dwp_5alloc3vecINtB4_3VechE15append_elementsCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	sub	sp, sp, #64
	.cfi_def_cfa_offset 64
	stp	x29, x30, [sp, #48]
	add	x29, sp, #48
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	.cfi_remember_state
	str	x0, [sp, #24]
	str	x1, [sp, #16]
	mov	x1, x2
	stur	x1, [x29, #-16]
	bl	__RNvMs_NtCsknDr5v74dwp_5alloc3vecINtB4_3VechE7reserveCs9aQHoIY0KOD_9addr2line
	ldr	x0, [sp, #24]
	ldur	x2, [x29, #-16]
	ldr	x8, [x0, #16]
	stur	x8, [x29, #-8]
	subs	x8, x2, #0
	b.hi	LBB16_2
	b	LBB16_1
LBB16_1:
	ldr	x9, [sp, #24]
	ldur	x10, [x29, #-16]
	ldr	x8, [x9, #16]
	add	x8, x8, x10
	str	x8, [x9, #16]
	.cfi_def_cfa wsp, 64
	ldp	x29, x30, [sp, #48]
	add	sp, sp, #64
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
LBB16_2:
	.cfi_restore_state
	ldur	x9, [x29, #-8]
	ldr	x8, [sp, #24]
	ldr	x8, [x8, #8]
	add	x8, x8, x9
	str	x8, [sp, #8]
	b	LBB16_3
LBB16_3:
	ldur	x4, [x29, #-16]
	ldr	x1, [sp, #8]
	ldr	x0, [sp, #16]
	mov	w8, #1
	mov	x3, x8
	mov	x2, x3
	adrp	x5, l_anon.1ab3f322853b693e282cbc3758959682.2@PAGE
	add	x5, x5, l_anon.1ab3f322853b693e282cbc3758959682.2@PAGEOFF
	bl	__RNvNvNtCsaHfKWZq67oM_4core3ptr19copy_nonoverlapping18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes
	b	LBB16_4
LBB16_4:
	ldr	x1, [sp, #16]
	ldr	x0, [sp, #8]
	ldur	x8, [x29, #-16]
	lsr	x2, x8, #0
	bl	_memcpy
	b	LBB16_1
	.cfi_endproc

	.p2align	2
__RNvNtCsaHfKWZq67oM_4core10intrinsics9cold_pathCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	ret
	.cfi_endproc

	.p2align	2
__RNvNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPp20offset_from_unsigned18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	b.hs	LBB18_2
	b	LBB18_1
LBB18_1:
	ldr	x3, [sp, #8]
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.19@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.19@PAGEOFF
	mov	w8, #403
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
__RNvNvMs_NtCsknDr5v74dwp_5alloc3vecINtB6_3VecppE7set_len18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	b.ls	LBB19_2
	b	LBB19_1
LBB19_1:
	ldr	x3, [sp, #8]
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.20@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.20@PAGEOFF
	mov	w8, #397
	mov	x1, x8
	mov	w8, #0
	and	w2, w8, #0x1
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking18panic_nounwind_fmt
LBB19_2:
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvNvNtCsaHfKWZq67oM_4core3ptr19copy_nonoverlapping18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	cbz	x4, LBB20_1
	b	LBB20_2
LBB20_1:
	mov	w8, #1
	sturb	w8, [x29, #-1]
	b	LBB20_3
LBB20_2:
	ldr	x8, [sp, #40]
	subs	x8, x8, #0
	cset	w8, eq
	sturb	w8, [x29, #-1]
	b	LBB20_3
LBB20_3:
	ldur	x1, [x29, #-32]
	ldr	x0, [sp, #24]
	ldurb	w8, [x29, #-1]
	str	w8, [sp, #16]
Ltmp28:
	bl	__RNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPu13is_aligned_toCs8GfL1Xlt9sI_21_01_variable_lifetimes
	str	w0, [sp, #20]
Ltmp29:
	b	LBB20_5
LBB20_4:
Ltmp34:
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking19panic_cannot_unwind
LBB20_5:
	ldr	w8, [sp, #20]
	tbnz	w8, #0, LBB20_7
	b	LBB20_6
LBB20_6:
	b	LBB20_8
LBB20_7:
	ldr	w8, [sp, #16]
	tbnz	w8, #0, LBB20_10
	b	LBB20_9
LBB20_8:
	b	LBB20_12
LBB20_9:
	ldr	x8, [sp, #24]
	cbnz	x8, LBB20_11
	b	LBB20_8
LBB20_10:
	b	LBB20_11
LBB20_11:
Ltmp30:
	ldur	x1, [x29, #-32]
	ldr	x0, [sp, #32]
	bl	__RNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPu13is_aligned_toCs8GfL1Xlt9sI_21_01_variable_lifetimes
	str	w0, [sp, #12]
Ltmp31:
	b	LBB20_13
LBB20_12:
	b	LBB20_20
LBB20_13:
	ldr	w8, [sp, #12]
	tbnz	w8, #0, LBB20_15
	b	LBB20_14
LBB20_14:
	b	LBB20_16
LBB20_15:
	ldurb	w8, [x29, #-1]
	tbnz	w8, #0, LBB20_18
	b	LBB20_17
LBB20_16:
	b	LBB20_12
LBB20_17:
	ldr	x8, [sp, #32]
	cbnz	x8, LBB20_19
	b	LBB20_16
LBB20_18:
	b	LBB20_19
LBB20_19:
Ltmp32:
	ldur	x3, [x29, #-24]
	ldr	x2, [sp, #40]
	ldr	x1, [sp, #32]
	ldr	x0, [sp, #24]
	bl	__RNvNvNtCsaHfKWZq67oM_4core9ub_checks23maybe_is_nonoverlapping7runtimeCs8GfL1Xlt9sI_21_01_variable_lifetimes
	str	w0, [sp, #8]
Ltmp33:
	b	LBB20_21
LBB20_20:
	ldur	x3, [x29, #-16]
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.21@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.21@PAGEOFF
	mov	w8, #567
	mov	x1, x8
	mov	w8, #0
	and	w2, w8, #0x1
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking18panic_nounwind_fmt
LBB20_21:
	ldr	w8, [sp, #8]
	tbnz	w8, #0, LBB20_22
	b	LBB20_20
LBB20_22:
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
GCC_except_table20:
Lexception2:
	.byte	255
	.byte	155
	.uleb128 Lttbase2-Lttbaseref2
Lttbaseref2:
	.byte	1
	.uleb128 Lcst_end2-Lcst_begin2
Lcst_begin2:
	.uleb128 Ltmp28-Lfunc_begin2
	.uleb128 Ltmp33-Ltmp28
	.uleb128 Ltmp34-Lfunc_begin2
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
__RNvNvNtCsaHfKWZq67oM_4core4hint16assert_unchecked18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	sub	sp, sp, #32
	.cfi_def_cfa_offset 32
	stp	x29, x30, [sp, #16]
	add	x29, sp, #16
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x1, [sp, #8]
	tbnz	w0, #0, LBB21_2
	b	LBB21_1
LBB21_1:
	ldr	x3, [sp, #8]
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.22@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.22@PAGEOFF
	mov	w8, #443
	mov	x1, x8
	mov	w8, #0
	and	w2, w8, #0x1
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking18panic_nounwind_fmt
LBB21_2:
	.cfi_def_cfa wsp, 32
	ldp	x29, x30, [sp, #16]
	add	sp, sp, #32
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvNvNtCsaHfKWZq67oM_4core9ub_checks23maybe_is_nonoverlapping7runtimeCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	cbnz	x8, LBB22_2
	b	LBB22_1
LBB22_1:
	ldr	x8, [sp, #16]
	ldr	x9, [sp, #24]
	ldr	x10, [sp, #32]
	stur	x10, [x29, #-16]
	mov	w10, #1
	stur	x10, [x29, #-24]
	ldur	x10, [x29, #-16]
	str	x10, [sp, #8]
	subs	x8, x8, x9
	b.lo	LBB22_4
	b	LBB22_3
LBB22_2:
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.23@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.23@PAGEOFF
	mov	w8, #61
	mov	x1, x8
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking14panic_nounwind
LBB22_3:
	ldr	x8, [sp, #16]
	ldr	x9, [sp, #24]
	subs	x8, x8, x9
	stur	x8, [x29, #-8]
	b	LBB22_5
LBB22_4:
	ldr	x8, [sp, #24]
	ldr	x9, [sp, #16]
	subs	x8, x8, x9
	stur	x8, [x29, #-8]
	b	LBB22_5
LBB22_5:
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
__RNvNvNtNtCsaHfKWZq67oM_4core5slice3raw14from_raw_parts18precondition_checkCs8GfL1Xlt9sI_21_01_variable_lifetimes:
Lfunc_begin3:
	.cfi_startproc
	.cfi_personality 155, _rust_eh_personality
	.cfi_lsda 16, Lexception3
	sub	sp, sp, #64
	.cfi_def_cfa_offset 64
	stp	x29, x30, [sp, #48]
	add	x29, sp, #48
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	str	x0, [sp]
	str	x1, [sp, #8]
	mov	x1, x2
	str	x3, [sp, #16]
	str	x4, [sp, #24]
Ltmp35:
	bl	__RNvMNtNtCsaHfKWZq67oM_4core3ptr9const_ptrPu13is_aligned_toCs8GfL1Xlt9sI_21_01_variable_lifetimes
	stur	w0, [x29, #-12]
Ltmp36:
	b	LBB23_2
LBB23_1:
Ltmp37:
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking19panic_cannot_unwind
LBB23_2:
	ldur	w8, [x29, #-12]
	tbnz	w8, #0, LBB23_4
	b	LBB23_3
LBB23_3:
	b	LBB23_5
LBB23_4:
	ldr	x8, [sp]
	cbnz	x8, LBB23_6
	b	LBB23_5
LBB23_5:
	b	LBB23_7
LBB23_6:
	ldr	x8, [sp, #8]
	cbz	x8, LBB23_8
	b	LBB23_9
LBB23_7:
	ldr	x3, [sp, #24]
	adrp	x0, l_anon.1ab3f322853b693e282cbc3758959682.24@PAGE
	add	x0, x0, l_anon.1ab3f322853b693e282cbc3758959682.24@PAGEOFF
	mov	w8, #559
	mov	x1, x8
	mov	w8, #0
	and	w2, w8, #0x1
	bl	__RNvNtCsaHfKWZq67oM_4core9panicking18panic_nounwind_fmt
LBB23_8:
	mov	x8, #-1
	stur	x8, [x29, #-8]
	b	LBB23_10
LBB23_9:
	ldr	x9, [sp, #8]
	mov	x8, #9223372036854775807
	udiv	x8, x8, x9
	stur	x8, [x29, #-8]
	b	LBB23_10
LBB23_10:
	ldr	x8, [sp, #16]
	ldur	x9, [x29, #-8]
	subs	x8, x8, x9
	b.ls	LBB23_12
	b	LBB23_11
LBB23_11:
	b	LBB23_7
LBB23_12:
	.cfi_def_cfa wsp, 64
	ldp	x29, x30, [sp, #48]
	add	sp, sp, #64
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
Lfunc_end3:
	.cfi_endproc
	.section	__TEXT,__gcc_except_tab
	.p2align	2, 0x0
GCC_except_table23:
Lexception3:
	.byte	255
	.byte	155
	.uleb128 Lttbase3-Lttbaseref3
Lttbaseref3:
	.byte	1
	.uleb128 Lcst_end3-Lcst_begin3
Lcst_begin3:
	.uleb128 Ltmp35-Lfunc_begin3
	.uleb128 Ltmp36-Ltmp35
	.uleb128 Ltmp37-Lfunc_begin3
	.byte	1
Lcst_end3:
	.byte	127
	.byte	0
	.p2align	2, 0x0
Lttbase3:
	.byte	0
	.p2align	2, 0x0

	.section	__TEXT,__text,regular,pure_instructions
	.p2align	2
__RNvXs1i_NtCsaHfKWZq67oM_4core3fmtRNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	ldr	x0, [x0]
	bl	__RNvXsq_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringNtNtCsaHfKWZq67oM_4core3fmt7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvXs1j_NtCsaHfKWZq67oM_4core3fmtQNtNtCsknDr5v74dwp_5alloc6string6StringNtB6_7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	stp	x29, x30, [sp, #-16]!
	.cfi_def_cfa_offset 16
	mov	x29, sp
	.cfi_def_cfa w29, 16
	.cfi_offset w30, -8
	.cfi_offset w29, -16
	ldr	x0, [x0]
	bl	__RNvXsq_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringNtNtCsaHfKWZq67oM_4core3fmt7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes
	.cfi_def_cfa wsp, 16
	ldp	x29, x30, [sp], #16
	.cfi_def_cfa_offset 0
	.cfi_restore w30
	.cfi_restore w29
	ret
	.cfi_endproc

	.p2align	2
__RNvXsK_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringINtNtCsaHfKWZq67oM_4core7convert4FromReE4fromCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	bl	__RINvXs_NvMNtCsknDr5v74dwp_5alloc5sliceSp9to_vec_inhNtB5_10ConvertVec6to_vecNtNtBa_5alloc6GlobalECs8GfL1Xlt9sI_21_01_variable_lifetimes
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
__RNvXsU_NtCslElat0oqjV8_3std7processuNtB5_11Termination6reportCs8GfL1Xlt9sI_21_01_variable_lifetimes:
	.cfi_startproc
	mov	w0, #0
	ret
	.cfi_endproc

	.p2align	2
__RNvXsq_NtCsknDr5v74dwp_5alloc6stringNtB5_6StringNtNtCsaHfKWZq67oM_4core3fmt7Display3fmtCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
__RNvYFEuINtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
__RNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_onceCs8GfL1Xlt9sI_21_01_variable_lifetimes:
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
	bl	__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0Cs8GfL1Xlt9sI_21_01_variable_lifetimes
	str	w0, [sp, #12]
	b	LBB30_1
LBB30_1:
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
	adrp	x0, __RNvCs8GfL1Xlt9sI_21_01_variable_lifetimes4main@PAGE
	add	x0, x0, __RNvCs8GfL1Xlt9sI_21_01_variable_lifetimes4main@PAGEOFF
	mov	w3, #0
	bl	__RINvNtCslElat0oqjV8_3std2rt10lang_startuECs8GfL1Xlt9sI_21_01_variable_lifetimes
	ldp	x29, x30, [sp], #16
	ret
	.cfi_endproc

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.1ab3f322853b693e282cbc3758959682.0:
	.asciz	"\000\000\000\000\000\000\000\000\b\000\000\000\000\000\000\000\b\000\000\000\000\000\000"
	.quad	__RNSNvYNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0INtNtNtCsaHfKWZq67oM_4core3ops8function6FnOnceuE9call_once6vtableCs8GfL1Xlt9sI_21_01_variable_lifetimes
	.quad	__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0Cs8GfL1Xlt9sI_21_01_variable_lifetimes
	.quad	__RNCINvNtCslElat0oqjV8_3std2rt10lang_startuE0Cs8GfL1Xlt9sI_21_01_variable_lifetimes

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.1:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ptr/mod.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.1ab3f322853b693e282cbc3758959682.2:
	.quad	l_anon.1ab3f322853b693e282cbc3758959682.1
	.asciz	"K\000\000\000\000\000\000\000*\002\000\000\005\000\000"

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.3:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.1ab3f322853b693e282cbc3758959682.4:
	.quad	l_anon.1ab3f322853b693e282cbc3758959682.3
	.asciz	"L\000\000\000\000\000\000\000]\b\000\000\t\000\000"

	.section	__TEXT,__const
l_anon.1ab3f322853b693e282cbc3758959682.5:
	.ascii	"hello"

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.6:
	.asciz	"\300\001 \300\001\n"

	.section	__TEXT,__const
l_anon.1ab3f322853b693e282cbc3758959682.7:
	.ascii	" world"

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.8:
	.asciz	"\300\001\n"

	.section	__TEXT,__const
l_anon.1ab3f322853b693e282cbc3758959682.9:
	.ascii	"is_aligned_to: align is not a power-of-two"

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.10:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ptr/const_ptr.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.1ab3f322853b693e282cbc3758959682.11:
	.quad	l_anon.1ab3f322853b693e282cbc3758959682.10
	.asciz	"Q\000\000\000\000\000\000\000N\005\000\000\r\000\000"

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.12:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ptr/non_null.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.1ab3f322853b693e282cbc3758959682.13:
	.quad	l_anon.1ab3f322853b693e282cbc3758959682.12
	.asciz	"P\000\000\000\000\000\000\000\202\003\000\000 \000\000"

	.section	__TEXT,__const
l_anon.1ab3f322853b693e282cbc3758959682.14:
	.ascii	"assertion failed: 0 < pointee_size && pointee_size <= isize::MAX as usize"

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.15:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/iter.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.1ab3f322853b693e282cbc3758959682.16:
	.quad	l_anon.1ab3f322853b693e282cbc3758959682.15
	.asciz	"N\000\000\000\000\000\000\000\214\000\000\000\001\000\000"

	.section	__TEXT,__cstring,cstring_literals
l_anon.1ab3f322853b693e282cbc3758959682.17:
	.asciz	"/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/raw_vec/mod.rs"

	.section	__DATA,__const
	.p2align	3, 0x0
l_anon.1ab3f322853b693e282cbc3758959682.18:
	.quad	l_anon.1ab3f322853b693e282cbc3758959682.17
	.asciz	"P\000\000\000\000\000\000\000\312\001\000\000\025\000\000"

	.section	__TEXT,__const
l_anon.1ab3f322853b693e282cbc3758959682.19:
	.ascii	"unsafe precondition(s) violated: ptr::offset_from_unsigned requires `self >= origin`\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

l_anon.1ab3f322853b693e282cbc3758959682.20:
	.ascii	"unsafe precondition(s) violated: Vec::set_len requires that new_len <= capacity()\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

l_anon.1ab3f322853b693e282cbc3758959682.21:
	.ascii	"unsafe precondition(s) violated: ptr::copy_nonoverlapping requires that both pointer arguments are aligned and non-null and the specified memory ranges do not overlap\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

l_anon.1ab3f322853b693e282cbc3758959682.22:
	.ascii	"unsafe precondition(s) violated: hint::assert_unchecked must never be called when the condition is false\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

l_anon.1ab3f322853b693e282cbc3758959682.23:
	.ascii	"is_nonoverlapping: `size_of::<T>() * count` overflows a usize"

l_anon.1ab3f322853b693e282cbc3758959682.24:
	.ascii	"unsafe precondition(s) violated: slice::from_raw_parts requires the pointer to be aligned and non-null, and the total size of the slice not to exceed `isize::MAX`\n\nThis indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety."

.subsections_via_symbols
