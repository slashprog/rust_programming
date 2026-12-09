DefId(0:3 ~ 01_variable_lifetimes[30ab]::main):
params: [
]
body:
    Expr {
        ty: ()
        temp_scope_id: 128
        span: 01_variable_lifetimes.rs:1:11: 22:2 (#0)
        kind: 
            Scope {
                region_scope: Node(128)
                hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).128)
                value:
                    Expr {
                        ty: ()
                        temp_scope_id: 128
                        span: 01_variable_lifetimes.rs:1:11: 22:2 (#0)
                        kind: 
                            Block {
                                targeted_by_break: false
                                span: 01_variable_lifetimes.rs:1:11: 22:2 (#0)
                                region_scope: Node(1)
                                safety_mode: Safe
                                stmts: [
                                    Stmt {
                                        kind: Let {
                                            remainder_scope: Remainder { block: 1, first_statement_index: 0}
                                            init_scope: Node(2)
                                            pattern: 
                                                Pat {
                                                    ty: std::string::String
                                                    span: 01_variable_lifetimes.rs:2:9: 2:14 (#0)
                                                    kind: PatKind {
                                                        Binding {
                                                            name: "s"
                                                            mode: BindingMode(No, Mut)
                                                            var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).10))
                                                            ty: std::string::String
                                                            is_primary: true
                                                            is_shorthand: false
                                                            subpattern: None
                                                        }
                                                    }
                                                }
                                            ,
                                            initializer: Some(
                                                Expr {
                                                    ty: std::string::String
                                                    temp_scope_id: 3
                                                    span: 01_variable_lifetimes.rs:2:17: 2:38 (#0)
                                                    kind: 
                                                        Scope {
                                                            region_scope: Node(3)
                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).3)
                                                            value:
                                                                Expr {
                                                                    ty: std::string::String
                                                                    temp_scope_id: 3
                                                                    span: 01_variable_lifetimes.rs:2:17: 2:38 (#0)
                                                                    kind: 
                                                                        Call {
                                                                            ty: FnDef(DefId(2:4099 ~ core[eff6]::convert::From::from), Binder { value: [std::string::String, &'{erased} str], bound_vars: [] })
                                                                            from_hir_call: true
                                                                            fn_span: 01_variable_lifetimes.rs:2:17: 2:38 (#0)
                                                                            fun:
                                                                                Expr {
                                                                                    ty: FnDef(DefId(2:4099 ~ core[eff6]::convert::From::from), Binder { value: [std::string::String, &'{erased} str], bound_vars: [] })
                                                                                    temp_scope_id: 4
                                                                                    span: 01_variable_lifetimes.rs:2:17: 2:29 (#0)
                                                                                    kind: 
                                                                                        Scope {
                                                                                            region_scope: Node(4)
                                                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).4)
                                                                                            value:
                                                                                                Expr {
                                                                                                    ty: FnDef(DefId(2:4099 ~ core[eff6]::convert::From::from), Binder { value: [std::string::String, &'{erased} str], bound_vars: [] })
                                                                                                    temp_scope_id: 4
                                                                                                    span: 01_variable_lifetimes.rs:2:17: 2:29 (#0)
                                                                                                    kind: 
                                                                                                        ZstLiteral(user_ty: Some(Canonical { value: UserType { kind: TypeOf(DefId(2:4099 ~ core[eff6]::convert::From::from), UserArgs { args: [std::string::String, ^c_0], user_self_ty: None }), bounds: [] }, max_universe: U0, var_kinds: [Ty { ui: U0, sub_root: 0 }] }))
                                                                                                }
                                                                                        }
                                                                                }
                                                                            args: [
                                                                                Expr {
                                                                                    ty: &'{erased} str
                                                                                    temp_scope_id: 8
                                                                                    span: 01_variable_lifetimes.rs:2:30: 2:37 (#0)
                                                                                    kind: 
                                                                                        Scope {
                                                                                            region_scope: Node(8)
                                                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).8)
                                                                                            value:
                                                                                                Expr {
                                                                                                    ty: &'{erased} str
                                                                                                    temp_scope_id: 8
                                                                                                    span: 01_variable_lifetimes.rs:2:30: 2:37 (#0)
                                                                                                    kind: 
                                                                                                        Literal( lit: Spanned { node: Str("hello", Cooked), span: 01_variable_lifetimes.rs:2:30: 2:37 (#0) }, neg: false)

                                                                                                }
                                                                                        }
                                                                                }
                                                                            ]
                                                                        }
                                                                }
                                                        }
                                                }
                                            )
                                            else_block: None
                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).9)
                                            span: 01_variable_lifetimes.rs:2:5: 2:38 (#0)
                                        }
                                    }
                                    Stmt {
                                        kind: Let {
                                            remainder_scope: Remainder { block: 1, first_statement_index: 1}
                                            init_scope: Node(11)
                                            pattern: 
                                                Pat {
                                                    ty: &'{erased} std::string::String
                                                    span: 01_variable_lifetimes.rs:6:9: 6:11 (#0)
                                                    kind: PatKind {
                                                        Binding {
                                                            name: "r1"
                                                            mode: BindingMode(No, Not)
                                                            var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).16))
                                                            ty: &'{erased} std::string::String
                                                            is_primary: true
                                                            is_shorthand: false
                                                            subpattern: None
                                                        }
                                                    }
                                                }
                                            ,
                                            initializer: Some(
                                                Expr {
                                                    ty: &'{erased} std::string::String
                                                    temp_scope_id: 12
                                                    span: 01_variable_lifetimes.rs:6:14: 6:16 (#0)
                                                    kind: 
                                                        Scope {
                                                            region_scope: Node(12)
                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).12)
                                                            value:
                                                                Expr {
                                                                    ty: &'{erased} std::string::String
                                                                    temp_scope_id: 12
                                                                    span: 01_variable_lifetimes.rs:6:14: 6:16 (#0)
                                                                    kind: 
                                                                        Borrow (
                                                                            borrow_kind: Shared
                                                                            arg:
                                                                                Expr {
                                                                                    ty: std::string::String
                                                                                    temp_scope_id: 13
                                                                                    span: 01_variable_lifetimes.rs:6:15: 6:16 (#0)
                                                                                    kind: 
                                                                                        Scope {
                                                                                            region_scope: Node(13)
                                                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).13)
                                                                                            value:
                                                                                                Expr {
                                                                                                    ty: std::string::String
                                                                                                    temp_scope_id: 13
                                                                                                    span: 01_variable_lifetimes.rs:6:15: 6:16 (#0)
                                                                                                    kind: 
                                                                                                        VarRef {
                                                                                                            id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).10))
                                                                                                        }
                                                                                                }
                                                                                        }
                                                                                }
                                                                        )
                                                                }
                                                        }
                                                }
                                            )
                                            else_block: None
                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).15)
                                            span: 01_variable_lifetimes.rs:6:5: 6:16 (#0)
                                        }
                                    }
                                    Stmt {
                                        kind: Let {
                                            remainder_scope: Remainder { block: 1, first_statement_index: 2}
                                            init_scope: Node(17)
                                            pattern: 
                                                Pat {
                                                    ty: &'{erased} std::string::String
                                                    span: 01_variable_lifetimes.rs:8:9: 8:11 (#0)
                                                    kind: PatKind {
                                                        Binding {
                                                            name: "r2"
                                                            mode: BindingMode(No, Not)
                                                            var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).22))
                                                            ty: &'{erased} std::string::String
                                                            is_primary: true
                                                            is_shorthand: false
                                                            subpattern: None
                                                        }
                                                    }
                                                }
                                            ,
                                            initializer: Some(
                                                Expr {
                                                    ty: &'{erased} std::string::String
                                                    temp_scope_id: 18
                                                    span: 01_variable_lifetimes.rs:8:14: 8:16 (#0)
                                                    kind: 
                                                        Scope {
                                                            region_scope: Node(18)
                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).18)
                                                            value:
                                                                Expr {
                                                                    ty: &'{erased} std::string::String
                                                                    temp_scope_id: 18
                                                                    span: 01_variable_lifetimes.rs:8:14: 8:16 (#0)
                                                                    kind: 
                                                                        Borrow (
                                                                            borrow_kind: Shared
                                                                            arg:
                                                                                Expr {
                                                                                    ty: std::string::String
                                                                                    temp_scope_id: 19
                                                                                    span: 01_variable_lifetimes.rs:8:15: 8:16 (#0)
                                                                                    kind: 
                                                                                        Scope {
                                                                                            region_scope: Node(19)
                                                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).19)
                                                                                            value:
                                                                                                Expr {
                                                                                                    ty: std::string::String
                                                                                                    temp_scope_id: 19
                                                                                                    span: 01_variable_lifetimes.rs:8:15: 8:16 (#0)
                                                                                                    kind: 
                                                                                                        VarRef {
                                                                                                            id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).10))
                                                                                                        }
                                                                                                }
                                                                                        }
                                                                                }
                                                                        )
                                                                }
                                                        }
                                                }
                                            )
                                            else_block: None
                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).21)
                                            span: 01_variable_lifetimes.rs:8:5: 8:16 (#0)
                                        }
                                    }
                                    Stmt {
                                        kind: Expr {
                                            scope: Node(74)
                                            expr:
                                                Expr {
                                                    ty: ()
                                                    temp_scope_id: 23
                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:147:23: 149:6 (#4)
                                                    kind: 
                                                        Scope {
                                                            region_scope: Node(23)
                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).23)
                                                            value:
                                                                Expr {
                                                                    ty: ()
                                                                    temp_scope_id: 23
                                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:147:23: 149:6 (#4)
                                                                    kind: 
                                                                        Block {
                                                                            targeted_by_break: false
                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:147:23: 149:6 (#4)
                                                                            region_scope: Node(24)
                                                                            safety_mode: Safe
                                                                            stmts: [
                                                                                Stmt {
                                                                                    kind: Expr {
                                                                                        scope: Node(73)
                                                                                        expr:
                                                                                            Expr {
                                                                                                ty: ()
                                                                                                temp_scope_id: 25
                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:62 (#4)
                                                                                                kind: 
                                                                                                    Scope {
                                                                                                        region_scope: Node(25)
                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).25)
                                                                                                        value:
                                                                                                            Expr {
                                                                                                                ty: ()
                                                                                                                temp_scope_id: 25
                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:62 (#4)
                                                                                                                kind: 
                                                                                                                    Call {
                                                                                                                        ty: FnDef(DefId(1:3406 ~ std[6e36]::io::stdio::_print), Binder { value: [], bound_vars: [Region(BrNamed(DefId(1:14204 ~ std[6e36]::io::stdio::_print::'_)))] })
                                                                                                                        from_hir_call: true
                                                                                                                        fn_span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:62 (#4)
                                                                                                                        fun:
                                                                                                                            Expr {
                                                                                                                                ty: FnDef(DefId(1:3406 ~ std[6e36]::io::stdio::_print), Binder { value: [], bound_vars: [Region(BrNamed(DefId(1:14204 ~ std[6e36]::io::stdio::_print::'_)))] })
                                                                                                                                temp_scope_id: 26
                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:27 (#4)
                                                                                                                                kind: 
                                                                                                                                    Scope {
                                                                                                                                        region_scope: Node(26)
                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).26)
                                                                                                                                        value:
                                                                                                                                            Expr {
                                                                                                                                                ty: FnDef(DefId(1:3406 ~ std[6e36]::io::stdio::_print), Binder { value: [], bound_vars: [Region(BrNamed(DefId(1:14204 ~ std[6e36]::io::stdio::_print::'_)))] })
                                                                                                                                                temp_scope_id: 26
                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:27 (#4)
                                                                                                                                                kind: 
                                                                                                                                                    ZstLiteral(user_ty: None)
                                                                                                                                            }
                                                                                                                                    }
                                                                                                                            }
                                                                                                                        args: [
                                                                                                                            Expr {
                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                temp_scope_id: 30
                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#5)
                                                                                                                                kind: 
                                                                                                                                    Scope {
                                                                                                                                        region_scope: Node(30)
                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).30)
                                                                                                                                        value:
                                                                                                                                            Expr {
                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                temp_scope_id: 30
                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#5)
                                                                                                                                                kind: 
                                                                                                                                                    Block {
                                                                                                                                                        targeted_by_break: false
                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                        region_scope: Node(72)
                                                                                                                                                        safety_mode: Safe
                                                                                                                                                        stmts: [
                                                                                                                                                            Stmt {
                                                                                                                                                                kind: Let {
                                                                                                                                                                    remainder_scope: Remainder { block: 72, first_statement_index: 0}
                                                                                                                                                                    init_scope: Node(40)
                                                                                                                                                                    pattern: 
                                                                                                                                                                        Pat {
                                                                                                                                                                            ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                            kind: PatKind {
                                                                                                                                                                                Binding {
                                                                                                                                                                                    name: "args"
                                                                                                                                                                                    mode: BindingMode(No, Not)
                                                                                                                                                                                    var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).31))
                                                                                                                                                                                    ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                                    is_primary: true
                                                                                                                                                                                    is_shorthand: false
                                                                                                                                                                                    subpattern: None
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                    ,
                                                                                                                                                                    initializer: Some(
                                                                                                                                                                        Expr {
                                                                                                                                                                            ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                            temp_scope_id: 38
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                            kind: 
                                                                                                                                                                                Scope {
                                                                                                                                                                                    region_scope: Node(38)
                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).38)
                                                                                                                                                                                    value:
                                                                                                                                                                                        Expr {
                                                                                                                                                                                            ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                                            temp_scope_id: 38
                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                            kind: 
                                                                                                                                                                                                Tuple {
                                                                                                                                                                                                    fields: [
                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                            temp_scope_id: 34
                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:23: 10:25 (#9)
                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                    region_scope: Node(34)
                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).34)
                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                            temp_scope_id: 34
                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:23: 10:25 (#9)
                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: &'{erased} std::string::String
                                                                                                                                                                                                                                            temp_scope_id: 32
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:23: 10:25 (#0)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(32)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).32)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: &'{erased} std::string::String
                                                                                                                                                                                                                                                            temp_scope_id: 32
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:23: 10:25 (#0)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                VarRef {
                                                                                                                                                                                                                                                                    id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).16))
                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                )
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                }
                                                                                                                                                                                                        }
                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                            temp_scope_id: 37
                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:27: 10:29 (#9)
                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                    region_scope: Node(37)
                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).37)
                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                            temp_scope_id: 37
                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:27: 10:29 (#9)
                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: &'{erased} std::string::String
                                                                                                                                                                                                                                            temp_scope_id: 35
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:27: 10:29 (#0)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(35)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).35)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: &'{erased} std::string::String
                                                                                                                                                                                                                                                            temp_scope_id: 35
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:27: 10:29 (#0)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                VarRef {
                                                                                                                                                                                                                                                                    id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).22))
                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                )
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    ]
                                                                                                                                                                                                }
                                                                                                                                                                                        }
                                                                                                                                                                                }
                                                                                                                                                                        }
                                                                                                                                                                    )
                                                                                                                                                                    else_block: None
                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).39)
                                                                                                                                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                            Stmt {
                                                                                                                                                                kind: Let {
                                                                                                                                                                    remainder_scope: Remainder { block: 72, first_statement_index: 1}
                                                                                                                                                                    init_scope: Node(60)
                                                                                                                                                                    pattern: 
                                                                                                                                                                        Pat {
                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                            kind: PatKind {
                                                                                                                                                                                Binding {
                                                                                                                                                                                    name: "args"
                                                                                                                                                                                    mode: BindingMode(No, Not)
                                                                                                                                                                                    var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).58))
                                                                                                                                                                                    ty: [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                    is_primary: true
                                                                                                                                                                                    is_shorthand: false
                                                                                                                                                                                    subpattern: None
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                    ,
                                                                                                                                                                    initializer: Some(
                                                                                                                                                                        Expr {
                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                            temp_scope_id: 57
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                            kind: 
                                                                                                                                                                                Scope {
                                                                                                                                                                                    region_scope: Node(57)
                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).57)
                                                                                                                                                                                    value:
                                                                                                                                                                                        Expr {
                                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                            temp_scope_id: 57
                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                            kind: 
                                                                                                                                                                                                Array {
                                                                                                                                                                                                    fields: [
                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                            ty: core::fmt::rt::Argument<'{erased}>
                                                                                                                                                                                                            temp_scope_id: 48
                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:15: 10:17 (#9)
                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                    region_scope: Node(48)
                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).48)
                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                            ty: core::fmt::rt::Argument<'{erased}>
                                                                                                                                                                                                                            temp_scope_id: 48
                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:15: 10:17 (#9)
                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                Call {
                                                                                                                                                                                                                                    ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                    from_hir_call: true
                                                                                                                                                                                                                                    fn_span: 01_variable_lifetimes.rs:10:15: 10:17 (#9)
                                                                                                                                                                                                                                    fun:
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                            temp_scope_id: 47
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:15: 10:17 (#9)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(47)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).47)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                                            temp_scope_id: 47
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:15: 10:17 (#9)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                ZstLiteral(user_ty: Some(Canonical { value: UserType { kind: TypeOf(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), UserArgs { args: ['^c_0, ^c_1], user_self_ty: Some(UserSelfTy { impl_def_id: DefId(2:14043 ~ core[eff6]::fmt::rt::{impl#0}), self_ty: core::fmt::rt::Argument<'^c_2> }) }), bounds: [] }, max_universe: U0, var_kinds: [Region(U0), Ty { ui: U0, sub_root: 1 }, Region(U0)] }))
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    args: [
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                                            temp_scope_id: 43
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:23: 10:25 (#9)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(43)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).43)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                                                            temp_scope_id: 43
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:23: 10:25 (#9)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                            ty: &'{erased} std::string::String
                                                                                                                                                                                                                                                                            temp_scope_id: 43
                                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:23: 10:25 (#9)
                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                Deref {
                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                        ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                                                                                        temp_scope_id: 43
                                                                                                                                                                                                                                                                                        span: 01_variable_lifetimes.rs:10:23: 10:25 (#9)
                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                            Field {
                                                                                                                                                                                                                                                                                                variant_index: 0
                                                                                                                                                                                                                                                                                                name: 0
                                                                                                                                                                                                                                                                                                lhs:
                                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                                        ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                                                                                                                                                        temp_scope_id: 42
                                                                                                                                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                                            Scope {
                                                                                                                                                                                                                                                                                                                region_scope: Node(42)
                                                                                                                                                                                                                                                                                                                hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).42)
                                                                                                                                                                                                                                                                                                                value:
                                                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                                                        ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                                                                                                                                                                        temp_scope_id: 42
                                                                                                                                                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                                                            VarRef {
                                                                                                                                                                                                                                                                                                                                id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).31))
                                                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                )
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    ]
                                                                                                                                                                                                                                }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                }
                                                                                                                                                                                                        }
                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                            ty: core::fmt::rt::Argument<'{erased}>
                                                                                                                                                                                                            temp_scope_id: 56
                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:18: 10:20 (#9)
                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                    region_scope: Node(56)
                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).56)
                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                            ty: core::fmt::rt::Argument<'{erased}>
                                                                                                                                                                                                                            temp_scope_id: 56
                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:18: 10:20 (#9)
                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                Call {
                                                                                                                                                                                                                                    ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                    from_hir_call: true
                                                                                                                                                                                                                                    fn_span: 01_variable_lifetimes.rs:10:18: 10:20 (#9)
                                                                                                                                                                                                                                    fun:
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                            temp_scope_id: 55
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:18: 10:20 (#9)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(55)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).55)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                                            temp_scope_id: 55
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:18: 10:20 (#9)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                ZstLiteral(user_ty: Some(Canonical { value: UserType { kind: TypeOf(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), UserArgs { args: ['^c_0, ^c_1], user_self_ty: Some(UserSelfTy { impl_def_id: DefId(2:14043 ~ core[eff6]::fmt::rt::{impl#0}), self_ty: core::fmt::rt::Argument<'^c_2> }) }), bounds: [] }, max_universe: U0, var_kinds: [Region(U0), Ty { ui: U0, sub_root: 1 }, Region(U0)] }))
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    args: [
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                                            temp_scope_id: 51
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:27: 10:29 (#9)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(51)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).51)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                                                            temp_scope_id: 51
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:27: 10:29 (#9)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                            ty: &'{erased} std::string::String
                                                                                                                                                                                                                                                                            temp_scope_id: 51
                                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:10:27: 10:29 (#9)
                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                Deref {
                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                        ty: &'{erased} &'{erased} std::string::String
                                                                                                                                                                                                                                                                                        temp_scope_id: 51
                                                                                                                                                                                                                                                                                        span: 01_variable_lifetimes.rs:10:27: 10:29 (#9)
                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                            Field {
                                                                                                                                                                                                                                                                                                variant_index: 0
                                                                                                                                                                                                                                                                                                name: 1
                                                                                                                                                                                                                                                                                                lhs:
                                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                                        ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                                                                                                                                                        temp_scope_id: 50
                                                                                                                                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                                            Scope {
                                                                                                                                                                                                                                                                                                                region_scope: Node(50)
                                                                                                                                                                                                                                                                                                                hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).50)
                                                                                                                                                                                                                                                                                                                value:
                                                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                                                        ty: (&'{erased} &'{erased} std::string::String, &'{erased} &'{erased} std::string::String)
                                                                                                                                                                                                                                                                                                                        temp_scope_id: 50
                                                                                                                                                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                                                            VarRef {
                                                                                                                                                                                                                                                                                                                                id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).31))
                                                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                )
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    ]
                                                                                                                                                                                                                                }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    ]
                                                                                                                                                                                                }
                                                                                                                                                                                        }
                                                                                                                                                                                }
                                                                                                                                                                        }
                                                                                                                                                                    )
                                                                                                                                                                    else_block: None
                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).59)
                                                                                                                                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                        ]
                                                                                                                                                        expr:
                                                                                                                                                            Expr {
                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                temp_scope_id: 71
                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                kind: 
                                                                                                                                                                    Scope {
                                                                                                                                                                        region_scope: Node(71)
                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).71)
                                                                                                                                                                        value:
                                                                                                                                                                            Expr {
                                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                                temp_scope_id: 71
                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                kind: 
                                                                                                                                                                                    Block {
                                                                                                                                                                                        targeted_by_break: false
                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                        region_scope: Node(70)
                                                                                                                                                                                        safety_mode: BuiltinUnsafe
                                                                                                                                                                                        stmts: []
                                                                                                                                                                                        expr:
                                                                                                                                                                                            Expr {
                                                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                                                temp_scope_id: 69
                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                kind: 
                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                        region_scope: Node(69)
                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).69)
                                                                                                                                                                                                        value:
                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                                                                temp_scope_id: 69
                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                    Call {
                                                                                                                                                                                                                        ty: FnDef(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), Binder { value: ['{erased}, 7_usize, 2_usize], bound_vars: [] })
                                                                                                                                                                                                                        from_hir_call: true
                                                                                                                                                                                                                        fn_span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                        fun:
                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                ty: FnDef(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), Binder { value: ['{erased}, 7_usize, 2_usize], bound_vars: [] })
                                                                                                                                                                                                                                temp_scope_id: 67
                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                                                        region_scope: Node(67)
                                                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).67)
                                                                                                                                                                                                                                        value:
                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                ty: FnDef(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), Binder { value: ['{erased}, 7_usize, 2_usize], bound_vars: [] })
                                                                                                                                                                                                                                                temp_scope_id: 67
                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                    ZstLiteral(user_ty: Some(Canonical { value: UserType { kind: TypeOf(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), UserArgs { args: ['^c_0, ^c_BoundConst { var: 1, .. }, ^c_BoundConst { var: 2, .. }], user_self_ty: Some(UserSelfTy { impl_def_id: DefId(2:14151 ~ core[eff6]::fmt::{impl#5}), self_ty: std::fmt::Arguments<'^c_3> }) }), bounds: [] }, max_universe: U0, var_kinds: [Region(U0), Const(U0), Const(U0), Region(U0)] }))
                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        args: [
                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                ty: &'{erased} [u8; 7_usize]
                                                                                                                                                                                                                                temp_scope_id: 63
                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                                                        region_scope: Node(63)
                                                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).63)
                                                                                                                                                                                                                                        value:
                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                ty: &'{erased} [u8; 7_usize]
                                                                                                                                                                                                                                                temp_scope_id: 63
                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                    Borrow (
                                                                                                                                                                                                                                                        borrow_kind: Shared
                                                                                                                                                                                                                                                        arg:
                                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                                ty: [u8; 7_usize]
                                                                                                                                                                                                                                                                temp_scope_id: 63
                                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                                    Deref {
                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                            ty: &'{erased} [u8; 7_usize]
                                                                                                                                                                                                                                                                            temp_scope_id: 63
                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                Literal( lit: Spanned { node: ByteStr([192, 1, 32, 192, 1, 10, 0], Cooked), span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9) }, neg: false)

                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                    )
                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                ty: &'{erased} [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                                                                temp_scope_id: 68
                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                                                        region_scope: Node(68)
                                                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).68)
                                                                                                                                                                                                                                        value:
                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                ty: &'{erased} [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                                                                                temp_scope_id: 68
                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                    Borrow (
                                                                                                                                                                                                                                                        borrow_kind: Shared
                                                                                                                                                                                                                                                        arg:
                                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                                ty: [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                                                                                                temp_scope_id: 68
                                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                                    Deref {
                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                            ty: &'{erased} [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                                                                                                            temp_scope_id: 68
                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                                                                                                                            temp_scope_id: 62
                                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                                                                    region_scope: Node(62)
                                                                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).62)
                                                                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 2_usize]
                                                                                                                                                                                                                                                                                                            temp_scope_id: 62
                                                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#9)
                                                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                                                VarRef {
                                                                                                                                                                                                                                                                                                                    id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).58))
                                                                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                                )
                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                    )
                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        ]
                                                                                                                                                                                                                    }
                                                                                                                                                                                                            }
                                                                                                                                                                                                    }
                                                                                                                                                                                            }
                                                                                                                                                                                    }
                                                                                                                                                                            }
                                                                                                                                                                    }
                                                                                                                                                            }
                                                                                                                                                    }
                                                                                                                                            }
                                                                                                                                    }
                                                                                                                            }
                                                                                                                        ]
                                                                                                                    }
                                                                                                            }
                                                                                                    }
                                                                                            }
                                                                                    }
                                                                                }
                                                                            ]
                                                                            expr: []
                                                                        }
                                                                }
                                                        }
                                                }
                                        }
                                    }
                                    Stmt {
                                        kind: Let {
                                            remainder_scope: Remainder { block: 1, first_statement_index: 4}
                                            init_scope: Node(75)
                                            pattern: 
                                                Pat {
                                                    ty: &'{erased} mut std::string::String
                                                    span: 01_variable_lifetimes.rs:14:9: 14:11 (#0)
                                                    kind: PatKind {
                                                        Binding {
                                                            name: "r3"
                                                            mode: BindingMode(No, Not)
                                                            var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).80))
                                                            ty: &'{erased} mut std::string::String
                                                            is_primary: true
                                                            is_shorthand: false
                                                            subpattern: None
                                                        }
                                                    }
                                                }
                                            ,
                                            initializer: Some(
                                                Expr {
                                                    ty: &'{erased} mut std::string::String
                                                    temp_scope_id: 76
                                                    span: 01_variable_lifetimes.rs:14:14: 14:20 (#0)
                                                    kind: 
                                                        Scope {
                                                            region_scope: Node(76)
                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).76)
                                                            value:
                                                                Expr {
                                                                    ty: &'{erased} mut std::string::String
                                                                    temp_scope_id: 76
                                                                    span: 01_variable_lifetimes.rs:14:14: 14:20 (#0)
                                                                    kind: 
                                                                        Borrow (
                                                                            borrow_kind: Mut { kind: Default }
                                                                            arg:
                                                                                Expr {
                                                                                    ty: std::string::String
                                                                                    temp_scope_id: 77
                                                                                    span: 01_variable_lifetimes.rs:14:19: 14:20 (#0)
                                                                                    kind: 
                                                                                        Scope {
                                                                                            region_scope: Node(77)
                                                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).77)
                                                                                            value:
                                                                                                Expr {
                                                                                                    ty: std::string::String
                                                                                                    temp_scope_id: 77
                                                                                                    span: 01_variable_lifetimes.rs:14:19: 14:20 (#0)
                                                                                                    kind: 
                                                                                                        VarRef {
                                                                                                            id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).10))
                                                                                                        }
                                                                                                }
                                                                                        }
                                                                                }
                                                                        )
                                                                }
                                                        }
                                                }
                                            )
                                            else_block: None
                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).79)
                                            span: 01_variable_lifetimes.rs:14:5: 14:20 (#0)
                                        }
                                    }
                                    Stmt {
                                        kind: Expr {
                                            scope: Node(86)
                                            expr:
                                                Expr {
                                                    ty: ()
                                                    temp_scope_id: 81
                                                    span: 01_variable_lifetimes.rs:16:5: 16:26 (#0)
                                                    kind: 
                                                        Scope {
                                                            region_scope: Node(81)
                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).81)
                                                            value:
                                                                Expr {
                                                                    ty: ()
                                                                    temp_scope_id: 81
                                                                    span: 01_variable_lifetimes.rs:16:5: 16:26 (#0)
                                                                    kind: 
                                                                        Call {
                                                                            ty: FnDef(DefId(3:8702 ~ alloc[8f40]::string::{impl#0}::push_str), Binder { value: [], bound_vars: [Region(BrNamed(DefId(3:14136 ~ alloc[8f40]::string::{impl#0}::push_str::'_))), Region(BrNamed(DefId(3:14137 ~ alloc[8f40]::string::{impl#0}::push_str::'_#1)))] })
                                                                            from_hir_call: true
                                                                            fn_span: 01_variable_lifetimes.rs:16:8: 16:26 (#0)
                                                                            fun:
                                                                                Expr {
                                                                                    ty: FnDef(DefId(3:8702 ~ alloc[8f40]::string::{impl#0}::push_str), Binder { value: [], bound_vars: [Region(BrNamed(DefId(3:14136 ~ alloc[8f40]::string::{impl#0}::push_str::'_))), Region(BrNamed(DefId(3:14137 ~ alloc[8f40]::string::{impl#0}::push_str::'_#1)))] })
                                                                                    temp_scope_id: 81
                                                                                    span: 01_variable_lifetimes.rs:16:8: 16:16 (#0)
                                                                                    kind: 
                                                                                        ZstLiteral(user_ty: None)
                                                                                }
                                                                            args: [
                                                                                Expr {
                                                                                    ty: &'{erased} mut std::string::String
                                                                                    temp_scope_id: 83
                                                                                    span: 01_variable_lifetimes.rs:16:5: 16:7 (#0)
                                                                                    kind: 
                                                                                        Scope {
                                                                                            region_scope: Node(83)
                                                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).83)
                                                                                            value:
                                                                                                Expr {
                                                                                                    ty: &'{erased} mut std::string::String
                                                                                                    temp_scope_id: 83
                                                                                                    span: 01_variable_lifetimes.rs:16:5: 16:7 (#0)
                                                                                                    kind: 
                                                                                                        Borrow (
                                                                                                            borrow_kind: Mut { kind: TwoPhaseBorrow }
                                                                                                            arg:
                                                                                                                Expr {
                                                                                                                    ty: std::string::String
                                                                                                                    temp_scope_id: 83
                                                                                                                    span: 01_variable_lifetimes.rs:16:5: 16:7 (#0)
                                                                                                                    kind: 
                                                                                                                        Deref {
                                                                                                                            Expr {
                                                                                                                                ty: &'{erased} mut std::string::String
                                                                                                                                temp_scope_id: 83
                                                                                                                                span: 01_variable_lifetimes.rs:16:5: 16:7 (#0)
                                                                                                                                kind: 
                                                                                                                                    VarRef {
                                                                                                                                        id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).80))
                                                                                                                                    }
                                                                                                                            }
                                                                                                                        }
                                                                                                                }
                                                                                                        )
                                                                                                }
                                                                                        }
                                                                                }
                                                                                Expr {
                                                                                    ty: &'{erased} str
                                                                                    temp_scope_id: 85
                                                                                    span: 01_variable_lifetimes.rs:16:17: 16:25 (#0)
                                                                                    kind: 
                                                                                        Scope {
                                                                                            region_scope: Node(85)
                                                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).85)
                                                                                            value:
                                                                                                Expr {
                                                                                                    ty: &'{erased} str
                                                                                                    temp_scope_id: 85
                                                                                                    span: 01_variable_lifetimes.rs:16:17: 16:25 (#0)
                                                                                                    kind: 
                                                                                                        Borrow (
                                                                                                            borrow_kind: Shared
                                                                                                            arg:
                                                                                                                Expr {
                                                                                                                    ty: str
                                                                                                                    temp_scope_id: 85
                                                                                                                    span: 01_variable_lifetimes.rs:16:17: 16:25 (#0)
                                                                                                                    kind: 
                                                                                                                        Deref {
                                                                                                                            Expr {
                                                                                                                                ty: &'{erased} str
                                                                                                                                temp_scope_id: 85
                                                                                                                                span: 01_variable_lifetimes.rs:16:17: 16:25 (#0)
                                                                                                                                kind: 
                                                                                                                                    Literal( lit: Spanned { node: Str(" world", Cooked), span: 01_variable_lifetimes.rs:16:17: 16:25 (#0) }, neg: false)

                                                                                                                            }
                                                                                                                        }
                                                                                                                }
                                                                                                        )
                                                                                                }
                                                                                        }
                                                                                }
                                                                            ]
                                                                        }
                                                                }
                                                        }
                                                }
                                        }
                                    }
                                    Stmt {
                                        kind: Expr {
                                            scope: Node(127)
                                            expr:
                                                Expr {
                                                    ty: ()
                                                    temp_scope_id: 87
                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:147:23: 149:6 (#6)
                                                    kind: 
                                                        Scope {
                                                            region_scope: Node(87)
                                                            hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).87)
                                                            value:
                                                                Expr {
                                                                    ty: ()
                                                                    temp_scope_id: 87
                                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:147:23: 149:6 (#6)
                                                                    kind: 
                                                                        Block {
                                                                            targeted_by_break: false
                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:147:23: 149:6 (#6)
                                                                            region_scope: Node(88)
                                                                            safety_mode: Safe
                                                                            stmts: [
                                                                                Stmt {
                                                                                    kind: Expr {
                                                                                        scope: Node(126)
                                                                                        expr:
                                                                                            Expr {
                                                                                                ty: ()
                                                                                                temp_scope_id: 89
                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:62 (#6)
                                                                                                kind: 
                                                                                                    Scope {
                                                                                                        region_scope: Node(89)
                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).89)
                                                                                                        value:
                                                                                                            Expr {
                                                                                                                ty: ()
                                                                                                                temp_scope_id: 89
                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:62 (#6)
                                                                                                                kind: 
                                                                                                                    Call {
                                                                                                                        ty: FnDef(DefId(1:3406 ~ std[6e36]::io::stdio::_print), Binder { value: [], bound_vars: [Region(BrNamed(DefId(1:14204 ~ std[6e36]::io::stdio::_print::'_)))] })
                                                                                                                        from_hir_call: true
                                                                                                                        fn_span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:62 (#6)
                                                                                                                        fun:
                                                                                                                            Expr {
                                                                                                                                ty: FnDef(DefId(1:3406 ~ std[6e36]::io::stdio::_print), Binder { value: [], bound_vars: [Region(BrNamed(DefId(1:14204 ~ std[6e36]::io::stdio::_print::'_)))] })
                                                                                                                                temp_scope_id: 90
                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:27 (#6)
                                                                                                                                kind: 
                                                                                                                                    Scope {
                                                                                                                                        region_scope: Node(90)
                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).90)
                                                                                                                                        value:
                                                                                                                                            Expr {
                                                                                                                                                ty: FnDef(DefId(1:3406 ~ std[6e36]::io::stdio::_print), Binder { value: [], bound_vars: [Region(BrNamed(DefId(1:14204 ~ std[6e36]::io::stdio::_print::'_)))] })
                                                                                                                                                temp_scope_id: 90
                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:9: 148:27 (#6)
                                                                                                                                                kind: 
                                                                                                                                                    ZstLiteral(user_ty: None)
                                                                                                                                            }
                                                                                                                                    }
                                                                                                                            }
                                                                                                                        args: [
                                                                                                                            Expr {
                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                temp_scope_id: 94
                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#7)
                                                                                                                                kind: 
                                                                                                                                    Scope {
                                                                                                                                        region_scope: Node(94)
                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).94)
                                                                                                                                        value:
                                                                                                                                            Expr {
                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                temp_scope_id: 94
                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#7)
                                                                                                                                                kind: 
                                                                                                                                                    Block {
                                                                                                                                                        targeted_by_break: false
                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                        region_scope: Node(125)
                                                                                                                                                        safety_mode: Safe
                                                                                                                                                        stmts: [
                                                                                                                                                            Stmt {
                                                                                                                                                                kind: Let {
                                                                                                                                                                    remainder_scope: Remainder { block: 125, first_statement_index: 0}
                                                                                                                                                                    init_scope: Node(101)
                                                                                                                                                                    pattern: 
                                                                                                                                                                        Pat {
                                                                                                                                                                            ty: (&'{erased} &'{erased} mut std::string::String,)
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                            kind: PatKind {
                                                                                                                                                                                Binding {
                                                                                                                                                                                    name: "args"
                                                                                                                                                                                    mode: BindingMode(No, Not)
                                                                                                                                                                                    var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).95))
                                                                                                                                                                                    ty: (&'{erased} &'{erased} mut std::string::String,)
                                                                                                                                                                                    is_primary: true
                                                                                                                                                                                    is_shorthand: false
                                                                                                                                                                                    subpattern: None
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                    ,
                                                                                                                                                                    initializer: Some(
                                                                                                                                                                        Expr {
                                                                                                                                                                            ty: (&'{erased} &'{erased} mut std::string::String,)
                                                                                                                                                                            temp_scope_id: 99
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                            kind: 
                                                                                                                                                                                Scope {
                                                                                                                                                                                    region_scope: Node(99)
                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).99)
                                                                                                                                                                                    value:
                                                                                                                                                                                        Expr {
                                                                                                                                                                                            ty: (&'{erased} &'{erased} mut std::string::String,)
                                                                                                                                                                                            temp_scope_id: 99
                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                            kind: 
                                                                                                                                                                                                Tuple {
                                                                                                                                                                                                    fields: [
                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                            ty: &'{erased} &'{erased} mut std::string::String
                                                                                                                                                                                                            temp_scope_id: 98
                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:20: 18:22 (#11)
                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                    region_scope: Node(98)
                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).98)
                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                            ty: &'{erased} &'{erased} mut std::string::String
                                                                                                                                                                                                                            temp_scope_id: 98
                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:20: 18:22 (#11)
                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: &'{erased} mut std::string::String
                                                                                                                                                                                                                                            temp_scope_id: 96
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:20: 18:22 (#0)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(96)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).96)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: &'{erased} mut std::string::String
                                                                                                                                                                                                                                                            temp_scope_id: 96
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:20: 18:22 (#0)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                VarRef {
                                                                                                                                                                                                                                                                    id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).80))
                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                )
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    ]
                                                                                                                                                                                                }
                                                                                                                                                                                        }
                                                                                                                                                                                }
                                                                                                                                                                        }
                                                                                                                                                                    )
                                                                                                                                                                    else_block: None
                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).100)
                                                                                                                                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                            Stmt {
                                                                                                                                                                kind: Let {
                                                                                                                                                                    remainder_scope: Remainder { block: 125, first_statement_index: 1}
                                                                                                                                                                    init_scope: Node(113)
                                                                                                                                                                    pattern: 
                                                                                                                                                                        Pat {
                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                            kind: PatKind {
                                                                                                                                                                                Binding {
                                                                                                                                                                                    name: "args"
                                                                                                                                                                                    mode: BindingMode(No, Not)
                                                                                                                                                                                    var: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).111))
                                                                                                                                                                                    ty: [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                    is_primary: true
                                                                                                                                                                                    is_shorthand: false
                                                                                                                                                                                    subpattern: None
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                    ,
                                                                                                                                                                    initializer: Some(
                                                                                                                                                                        Expr {
                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                            temp_scope_id: 110
                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                            kind: 
                                                                                                                                                                                Scope {
                                                                                                                                                                                    region_scope: Node(110)
                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).110)
                                                                                                                                                                                    value:
                                                                                                                                                                                        Expr {
                                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                            temp_scope_id: 110
                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                            kind: 
                                                                                                                                                                                                Array {
                                                                                                                                                                                                    fields: [
                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                            ty: core::fmt::rt::Argument<'{erased}>
                                                                                                                                                                                                            temp_scope_id: 109
                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:15: 18:17 (#11)
                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                    region_scope: Node(109)
                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).109)
                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                            ty: core::fmt::rt::Argument<'{erased}>
                                                                                                                                                                                                                            temp_scope_id: 109
                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:15: 18:17 (#11)
                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                Call {
                                                                                                                                                                                                                                    ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} mut std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                    from_hir_call: true
                                                                                                                                                                                                                                    fn_span: 01_variable_lifetimes.rs:18:15: 18:17 (#11)
                                                                                                                                                                                                                                    fun:
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} mut std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                            temp_scope_id: 108
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:15: 18:17 (#11)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(108)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).108)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: FnDef(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), Binder { value: ['{erased}, &'{erased} mut std::string::String], bound_vars: [Region(BrNamed(DefId(2:91584 ~ core[eff6]::fmt::rt::{impl#0}::new_display::'_#3)))] })
                                                                                                                                                                                                                                                            temp_scope_id: 108
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:15: 18:17 (#11)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                ZstLiteral(user_ty: Some(Canonical { value: UserType { kind: TypeOf(DefId(2:14044 ~ core[eff6]::fmt::rt::{impl#0}::new_display), UserArgs { args: ['^c_0, ^c_1], user_self_ty: Some(UserSelfTy { impl_def_id: DefId(2:14043 ~ core[eff6]::fmt::rt::{impl#0}), self_ty: core::fmt::rt::Argument<'^c_2> }) }), bounds: [] }, max_universe: U0, var_kinds: [Region(U0), Ty { ui: U0, sub_root: 1 }, Region(U0)] }))
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    args: [
                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                            ty: &'{erased} &'{erased} mut std::string::String
                                                                                                                                                                                                                                            temp_scope_id: 104
                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:20: 18:22 (#11)
                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                    region_scope: Node(104)
                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).104)
                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                            ty: &'{erased} &'{erased} mut std::string::String
                                                                                                                                                                                                                                                            temp_scope_id: 104
                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:20: 18:22 (#11)
                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                            ty: &'{erased} mut std::string::String
                                                                                                                                                                                                                                                                            temp_scope_id: 104
                                                                                                                                                                                                                                                                            span: 01_variable_lifetimes.rs:18:20: 18:22 (#11)
                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                Deref {
                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                        ty: &'{erased} &'{erased} mut std::string::String
                                                                                                                                                                                                                                                                                        temp_scope_id: 104
                                                                                                                                                                                                                                                                                        span: 01_variable_lifetimes.rs:18:20: 18:22 (#11)
                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                            Field {
                                                                                                                                                                                                                                                                                                variant_index: 0
                                                                                                                                                                                                                                                                                                name: 0
                                                                                                                                                                                                                                                                                                lhs:
                                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                                        ty: (&'{erased} &'{erased} mut std::string::String,)
                                                                                                                                                                                                                                                                                                        temp_scope_id: 103
                                                                                                                                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                                            Scope {
                                                                                                                                                                                                                                                                                                                region_scope: Node(103)
                                                                                                                                                                                                                                                                                                                hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).103)
                                                                                                                                                                                                                                                                                                                value:
                                                                                                                                                                                                                                                                                                                    Expr {
                                                                                                                                                                                                                                                                                                                        ty: (&'{erased} &'{erased} mut std::string::String,)
                                                                                                                                                                                                                                                                                                                        temp_scope_id: 103
                                                                                                                                                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                                                                        kind: 
                                                                                                                                                                                                                                                                                                                            VarRef {
                                                                                                                                                                                                                                                                                                                                id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).95))
                                                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                )
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    ]
                                                                                                                                                                                                                                }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    ]
                                                                                                                                                                                                }
                                                                                                                                                                                        }
                                                                                                                                                                                }
                                                                                                                                                                        }
                                                                                                                                                                    )
                                                                                                                                                                    else_block: None
                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).112)
                                                                                                                                                                    span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                        ]
                                                                                                                                                        expr:
                                                                                                                                                            Expr {
                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                temp_scope_id: 124
                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                kind: 
                                                                                                                                                                    Scope {
                                                                                                                                                                        region_scope: Node(124)
                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).124)
                                                                                                                                                                        value:
                                                                                                                                                                            Expr {
                                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                                temp_scope_id: 124
                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                kind: 
                                                                                                                                                                                    Block {
                                                                                                                                                                                        targeted_by_break: false
                                                                                                                                                                                        span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                        region_scope: Node(123)
                                                                                                                                                                                        safety_mode: BuiltinUnsafe
                                                                                                                                                                                        stmts: []
                                                                                                                                                                                        expr:
                                                                                                                                                                                            Expr {
                                                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                                                temp_scope_id: 122
                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                kind: 
                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                        region_scope: Node(122)
                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).122)
                                                                                                                                                                                                        value:
                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                ty: std::fmt::Arguments<'{erased}>
                                                                                                                                                                                                                temp_scope_id: 122
                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                    Call {
                                                                                                                                                                                                                        ty: FnDef(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), Binder { value: ['{erased}, 4_usize, 1_usize], bound_vars: [] })
                                                                                                                                                                                                                        from_hir_call: true
                                                                                                                                                                                                                        fn_span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                        fun:
                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                ty: FnDef(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), Binder { value: ['{erased}, 4_usize, 1_usize], bound_vars: [] })
                                                                                                                                                                                                                                temp_scope_id: 120
                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                                                        region_scope: Node(120)
                                                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).120)
                                                                                                                                                                                                                                        value:
                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                ty: FnDef(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), Binder { value: ['{erased}, 4_usize, 1_usize], bound_vars: [] })
                                                                                                                                                                                                                                                temp_scope_id: 120
                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                    ZstLiteral(user_ty: Some(Canonical { value: UserType { kind: TypeOf(DefId(2:14153 ~ core[eff6]::fmt::{impl#5}::new), UserArgs { args: ['^c_0, ^c_BoundConst { var: 1, .. }, ^c_BoundConst { var: 2, .. }], user_self_ty: Some(UserSelfTy { impl_def_id: DefId(2:14151 ~ core[eff6]::fmt::{impl#5}), self_ty: std::fmt::Arguments<'^c_3> }) }), bounds: [] }, max_universe: U0, var_kinds: [Region(U0), Const(U0), Const(U0), Region(U0)] }))
                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        args: [
                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                ty: &'{erased} [u8; 4_usize]
                                                                                                                                                                                                                                temp_scope_id: 116
                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                                                        region_scope: Node(116)
                                                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).116)
                                                                                                                                                                                                                                        value:
                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                ty: &'{erased} [u8; 4_usize]
                                                                                                                                                                                                                                                temp_scope_id: 116
                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                    Borrow (
                                                                                                                                                                                                                                                        borrow_kind: Shared
                                                                                                                                                                                                                                                        arg:
                                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                                ty: [u8; 4_usize]
                                                                                                                                                                                                                                                                temp_scope_id: 116
                                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                                    Deref {
                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                            ty: &'{erased} [u8; 4_usize]
                                                                                                                                                                                                                                                                            temp_scope_id: 116
                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                Literal( lit: Spanned { node: ByteStr([192, 1, 10, 0], Cooked), span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11) }, neg: false)

                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                    )
                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                ty: &'{erased} [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                                                                temp_scope_id: 121
                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                    Scope {
                                                                                                                                                                                                                                        region_scope: Node(121)
                                                                                                                                                                                                                                        hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).121)
                                                                                                                                                                                                                                        value:
                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                ty: &'{erased} [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                                                                                temp_scope_id: 121
                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                    Borrow (
                                                                                                                                                                                                                                                        borrow_kind: Shared
                                                                                                                                                                                                                                                        arg:
                                                                                                                                                                                                                                                            Expr {
                                                                                                                                                                                                                                                                ty: [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                                                                                                temp_scope_id: 121
                                                                                                                                                                                                                                                                span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                kind: 
                                                                                                                                                                                                                                                                    Deref {
                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                            ty: &'{erased} [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                                                                                                            temp_scope_id: 121
                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                Borrow (
                                                                                                                                                                                                                                                                                    borrow_kind: Shared
                                                                                                                                                                                                                                                                                    arg:
                                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                                                                                                                            temp_scope_id: 115
                                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                                Scope {
                                                                                                                                                                                                                                                                                                    region_scope: Node(115)
                                                                                                                                                                                                                                                                                                    hir_id: HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).115)
                                                                                                                                                                                                                                                                                                    value:
                                                                                                                                                                                                                                                                                                        Expr {
                                                                                                                                                                                                                                                                                                            ty: [core::fmt::rt::Argument<'{erased}>; 1_usize]
                                                                                                                                                                                                                                                                                                            temp_scope_id: 115
                                                                                                                                                                                                                                                                                                            span: /rustc/d25cb07212941b71917f49611ea55e2472ac2f40/library/std/src/macros.rs:148:28: 148:61 (#11)
                                                                                                                                                                                                                                                                                                            kind: 
                                                                                                                                                                                                                                                                                                                VarRef {
                                                                                                                                                                                                                                                                                                                    id: LocalVarId(HirId(DefId(0:3 ~ 01_variable_lifetimes[30ab]::main).111))
                                                                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                                )
                                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                                    )
                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        ]
                                                                                                                                                                                                                    }
                                                                                                                                                                                                            }
                                                                                                                                                                                                    }
                                                                                                                                                                                            }
                                                                                                                                                                                    }
                                                                                                                                                                            }
                                                                                                                                                                    }
                                                                                                                                                            }
                                                                                                                                                    }
                                                                                                                                            }
                                                                                                                                    }
                                                                                                                            }
                                                                                                                        ]
                                                                                                                    }
                                                                                                            }
                                                                                                    }
                                                                                            }
                                                                                    }
                                                                                }
                                                                            ]
                                                                            expr: []
                                                                        }
                                                                }
                                                        }
                                                }
                                        }
                                    }
                                ]
                                expr: []
                            }
                    }
            }
    }


