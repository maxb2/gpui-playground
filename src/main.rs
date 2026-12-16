use gpui::{
    App, AppContext, Bounds, Context, Div, InteractiveElement, IntoElement, KeyBinding,
    ParentElement, QuitMode, Render, StatefulInteractiveElement, Styled, TaskExt, Window,
    WindowBounds, WindowOptions, actions, div, px, rgb, size,
};
use gpui_platform::application;
use num_parser::eval;

actions!(
    text_input,
    [
        _0, _1, _2, _3, _4, _5, _6, _7, _8, _9, Multiply, Add, Subtract, Divide, LParens, RParens,
        Equal
    ]
);

struct Calculator {
    state: String,
    num_has_decimal: bool,
    is_op: bool,
    err: bool,
}

impl Calculator {
    fn simplify(self: &mut Self) {
        let res = eval(&self.state);
        if res.is_err() {
            self.state = String::from("err");
            self.err = true;
        } else {
            self.state = res.expect("unreachable").to_string();
            self.num_has_decimal = true;
            self.is_op = false;
        }
    }
}

macro_rules! num_push {
    ($num:literal, $calc:ident, $cx:ident) => {
        if !$calc.err {
            $calc.state.push($num);
            $calc.is_op = false;
            $cx.notify();
        }
    };
}

macro_rules! op_push {
    ($op:literal, $calc:ident, $cx:ident) => {
        if !$calc.is_op && !$calc.err {
            $calc.state.push($op);
            $calc.is_op = true;
            $calc.num_has_decimal = false;
            $cx.notify();
        }
    };
}

fn calc_btn() -> Div {
    div()
        .px_4()
        .py_2()
        .bg(rgb(0x313244))
        .hover(|style| style.bg(rgb(0x45475a)))
        .rounded_md()
        .cursor_pointer()
        .text_color(rgb(0xcdd6f4))
}

impl Render for Calculator {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1e1e2e))
            .size_full()
            .justify_center()
            .items_center()
            .child(
                div()
                    .text_3xl()
                    .text_color(rgb(0xcdd6f4))
                    .child(self.state.clone()),
            )
            .child(
                div().flex().gap_2().child(
                    div()
                        .grid()
                        .grid_cols(4)
                        .grid_rows(5)
                        .child(
                            calc_btn()
                                .id("ac")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    calc.state = String::new();
                                    calc.is_op = false;
                                    calc.num_has_decimal = false;
                                    calc.err = false;
                                    cx.notify();
                                }))
                                .child("AC"),
                        )
                        .child(
                            calc_btn()
                                .id("lparens")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('(', calc, cx);
                                }))
                                .child("("),
                        )
                        .child(
                            calc_btn()
                                .id("rparens")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!(')', calc, cx);
                                }))
                                .child(")"),
                        )
                        .child(
                            calc_btn()
                                .id("div")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    op_push!('/', calc, cx);
                                }))
                                .child("÷"),
                        )
                        .child(
                            calc_btn()
                                .id("7")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('7', calc, cx);
                                }))
                                .child("7"),
                        )
                        .child(
                            calc_btn()
                                .id("8")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('8', calc, cx);
                                }))
                                .child("8"),
                        )
                        .child(
                            calc_btn()
                                .id("9")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('9', calc, cx);
                                }))
                                .child("9"),
                        )
                        .child(
                            calc_btn()
                                .id("mul")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    op_push!('*', calc, cx);
                                }))
                                .child("x"),
                        )
                        .child(
                            calc_btn()
                                .id("4")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('4', calc, cx);
                                }))
                                .child("4"),
                        )
                        .child(
                            calc_btn()
                                .id("5")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('5', calc, cx);
                                }))
                                .child("5"),
                        )
                        .child(
                            calc_btn()
                                .id("6")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('6', calc, cx);
                                }))
                                .child("6"),
                        )
                        .child(
                            calc_btn()
                                .id("sub")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    op_push!('-', calc, cx);
                                }))
                                .child("-"),
                        )
                        .child(
                            calc_btn()
                                .id("1")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('1', calc, cx);
                                }))
                                .child("1"),
                        )
                        .child(
                            calc_btn()
                                .id("2")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('2', calc, cx);
                                }))
                                .child("2"),
                        )
                        .child(
                            calc_btn()
                                .id("3")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('3', calc, cx);
                                }))
                                .child("3"),
                        )
                        .child(
                            calc_btn()
                                .id("add")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    op_push!('+', calc, cx);
                                }))
                                .child("+"),
                        )
                        .child(div())
                        .child(
                            calc_btn()
                                .id("0")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    num_push!('0', calc, cx);
                                }))
                                .child("0"),
                        )
                        .child(
                            calc_btn()
                                .id("decimal")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    if !calc.num_has_decimal {
                                        calc.num_has_decimal = true;
                                        calc.state.push('.');
                                        cx.notify();
                                    }
                                }))
                                .child("."),
                        )
                        .child(
                            calc_btn()
                                .id("eq")
                                .on_click(cx.listener(|calc, _, _, cx| {
                                    calc.simplify();
                                    cx.notify();
                                }))
                                .child("="),
                        ),
                ),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("0", _0, None),
                KeyBinding::new("1", _1, None),
                KeyBinding::new("2", _2, None),
                KeyBinding::new("3", _3, None),
                KeyBinding::new("4", _4, None),
                KeyBinding::new("5", _5, None),
                KeyBinding::new("6", _6, None),
                KeyBinding::new("7", _7, None),
                KeyBinding::new("8", _8, None),
                KeyBinding::new("9", _9, None),
                KeyBinding::new("*", Multiply, None),
                KeyBinding::new("/", Divide, None),
                KeyBinding::new("+", Add, None),
                KeyBinding::new("-", Subtract, None),
                KeyBinding::new("enter", Equal, None),
                KeyBinding::new("(", LParens, None),
                KeyBinding::new(")", RParens, None),
            ]);

            let bounds = Bounds::centered(None, size(px(300.0), px(400.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    let root = cx.new(|_| Calculator {
                        state: String::new(),
                        is_op: false,
                        num_has_decimal: false,
                        err: false,
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_0, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('0', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_1, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('1', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_2, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('2', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_3, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('3', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_4, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('4', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_5, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('5', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_6, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('6', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_7, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('7', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_8, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('8', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &_9, cx| {
                            root.update(cx, |calc, cx| {
                                num_push!('9', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &Multiply, cx| {
                            root.update(cx, |calc, cx| {
                                op_push!('*', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &Divide, cx| {
                            root.update(cx, |calc, cx| {
                                op_push!('/', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &Add, cx| {
                            root.update(cx, |calc, cx| {
                                op_push!('+', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &Subtract, cx| {
                            root.update(cx, |calc, cx| {
                                op_push!('-', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &LParens, cx| {
                            root.update(cx, |calc, cx| {
                                op_push!('(', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &RParens, cx| {
                            root.update(cx, |calc, cx| {
                                op_push!(')', calc, cx);
                            })
                        }
                    });

                    cx.on_action({
                        let root = root.clone();
                        move |_: &Equal, cx| {
                            root.update(cx, |calc, cx| {
                                calc.simplify();
                                cx.notify();
                            })
                        }
                    });

                    root
                },
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
