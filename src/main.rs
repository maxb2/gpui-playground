use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode,
    Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions, div,
    px, rgb, size,
};
use gpui_platform::application;

// struct Counter {
//     count: i32,
// }

#[derive(Clone, Copy)]
enum NumSign {
    Pos,
    Neg,
}

struct NumberString {
    nums: Vec<String>,
    sign: NumSign,
}

#[derive(Clone)]
struct CalculatorNumber {
    string: String,
    has_decimal: bool,
    sign: NumSign,
}

#[derive(PartialOrd, Ord, PartialEq, Eq)]
enum CalcOperation {
    Subtract,
    Add,
    Divide,
    Multiply,
    // Exponentiate,
}

struct Calculator {
    state: String,
    num_has_decimal: bool,
    is_op: bool,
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
                div()
                    .flex()
                    .gap_2()
                    // .child(
                    //     div()
                    //         .id("decrement")
                    //         .px_4()
                    //         .py_2()
                    //         .bg(rgb(0x313244))
                    //         .hover(|style| style.bg(rgb(0x45475a)))
                    //         .rounded_md()
                    //         .cursor_pointer()
                    //         .text_color(rgb(0xcdd6f4))
                    //         .on_click(cx.listener(|counter, _, _, cx| {
                    //             counter.count -= 1;
                    //             cx.notify();
                    //         }))
                    //         .child("−"),
                    // )
                    .child(
                        div()
                            .grid()
                            .grid_cols(4)
                            .grid_rows(5)
                            .child(
                                div()
                                    .id("ac")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state = String::new();
                                        calc.is_op = false;
                                        calc.num_has_decimal = false;
                                        cx.notify();
                                    }))
                                    .child("AC"),
                            )
                            .child(
                                div()
                                    .id("pm")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    // .on_click(cx.listener(|num_string, _, _, cx| {
                                    //     match num_string.sign {
                                    //         NumSign::Neg => num_string.sign = NumSign::Pos,
                                    //         NumSign::Pos => num_string.sign = NumSign::Neg,
                                    //     };
                                    //     cx.notify();
                                    // }))
                                    .child("+/-"),
                            )
                            .child(
                                div()
                                    .id("perc")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("%"),
                            )
                            .child(
                                div()
                                    .id("div")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        if !calc.is_op {
                                            calc.state.push('÷');
                                            calc.is_op = true;
                                            calc.num_has_decimal = false;
                                            cx.notify();
                                        }
                                    }))
                                    .child("÷"),
                            )
                            .child(
                                div()
                                    .id("7")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('7');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("7"),
                            )
                            .child(
                                div()
                                    .id("8")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('8');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("8"),
                            )
                            .child(
                                div()
                                    .id("9")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('9');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("9"),
                            )
                            .child(
                                div()
                                    .id("mul")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        if !calc.is_op {
                                            calc.state.push('x');
                                            calc.is_op = true;
                                            calc.num_has_decimal = false;
                                            cx.notify();
                                        }
                                    }))
                                    .child("x"),
                            )
                            .child(
                                div()
                                    .id("4")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('4');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("4"),
                            )
                            .child(
                                div()
                                    .id("5")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('5');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("5"),
                            )
                            .child(
                                div()
                                    .id("6")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('6');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("6"),
                            )
                            .child(
                                div()
                                    .id("sub")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        if !calc.is_op {
                                            calc.state.push('-');
                                            calc.is_op = true;
                                            calc.num_has_decimal = false;
                                            cx.notify();
                                        }
                                    }))
                                    .child("-"),
                            )
                            .child(
                                div()
                                    .id("1")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('1');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("1"),
                            )
                            .child(
                                div()
                                    .id("2")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('2');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("2"),
                            )
                            .child(
                                div()
                                    .id("3")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('3');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("3"),
                            )
                            .child(
                                div()
                                    .id("add")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        if !calc.is_op {
                                            calc.state.push('+');
                                            calc.is_op = true;
                                            calc.num_has_decimal = false;
                                            cx.notify();
                                        }
                                    }))
                                    .child("+"),
                            )
                            .child(div())
                            .child(
                                div()
                                    .id("0")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|calc, _, _, cx| {
                                        calc.state.push('0');
                                        calc.is_op = false;
                                        cx.notify();
                                    }))
                                    .child("0"),
                            )
                            .child(
                                div()
                                    .id("mant")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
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
                                div()
                                    .id("eq")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("="),
                            ),
                    ),
            )
    }
}

impl Render for NumberString {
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
                    .child(match self.sign {
                        NumSign::Pos => self.nums.join(""),
                        NumSign::Neg => String::from("-") + &self.nums.join(""),
                    }),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    // .child(
                    //     div()
                    //         .id("decrement")
                    //         .px_4()
                    //         .py_2()
                    //         .bg(rgb(0x313244))
                    //         .hover(|style| style.bg(rgb(0x45475a)))
                    //         .rounded_md()
                    //         .cursor_pointer()
                    //         .text_color(rgb(0xcdd6f4))
                    //         .on_click(cx.listener(|counter, _, _, cx| {
                    //             counter.count -= 1;
                    //             cx.notify();
                    //         }))
                    //         .child("−"),
                    // )
                    .child(
                        div()
                            .grid()
                            .grid_cols(4)
                            .grid_rows(5)
                            .child(
                                div()
                                    .id("ac")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums = Vec::new();
                                        num_string.sign = NumSign::Pos;
                                        cx.notify();
                                    }))
                                    .child("AC"),
                            )
                            .child(
                                div()
                                    .id("pm")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        match num_string.sign {
                                            NumSign::Neg => num_string.sign = NumSign::Pos,
                                            NumSign::Pos => num_string.sign = NumSign::Neg,
                                        };
                                        cx.notify();
                                    }))
                                    .child("+/-"),
                            )
                            .child(
                                div()
                                    .id("perc")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("%"),
                            )
                            .child(
                                div()
                                    .id("div")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("÷"),
                            )
                            .child(
                                div()
                                    .id("7")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("7"));
                                        cx.notify();
                                    }))
                                    .child("7"),
                            )
                            .child(
                                div()
                                    .id("8")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("8"));
                                        cx.notify();
                                    }))
                                    .child("8"),
                            )
                            .child(
                                div()
                                    .id("9")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("9"));
                                        cx.notify();
                                    }))
                                    .child("9"),
                            )
                            .child(
                                div()
                                    .id("mul")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("x"),
                            )
                            .child(
                                div()
                                    .id("4")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("4"));
                                        cx.notify();
                                    }))
                                    .child("4"),
                            )
                            .child(
                                div()
                                    .id("5")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("5"));
                                        cx.notify();
                                    }))
                                    .child("5"),
                            )
                            .child(
                                div()
                                    .id("6")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("6"));
                                        cx.notify();
                                    }))
                                    .child("6"),
                            )
                            .child(
                                div()
                                    .id("sub")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("-"),
                            )
                            .child(
                                div()
                                    .id("1")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("1"));
                                        cx.notify();
                                    }))
                                    .child("1"),
                            )
                            .child(
                                div()
                                    .id("2")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("2"));
                                        cx.notify();
                                    }))
                                    .child("2"),
                            )
                            .child(
                                div()
                                    .id("3")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("3"));
                                        cx.notify();
                                    }))
                                    .child("3"),
                            )
                            .child(
                                div()
                                    .id("add")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("+"),
                            )
                            .child(div())
                            .child(
                                div()
                                    .id("0")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("0"));
                                        cx.notify();
                                    }))
                                    .child("0"),
                            )
                            .child(
                                div()
                                    .id("mant")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .on_click(cx.listener(|num_string, _, _, cx| {
                                        num_string.nums.push(String::from("."));
                                        cx.notify();
                                    }))
                                    .child("."),
                            )
                            .child(
                                div()
                                    .id("eq")
                                    .px_4()
                                    .py_2()
                                    .bg(rgb(0x313244))
                                    .hover(|style| style.bg(rgb(0x45475a)))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("="),
                            ),
                    ),
            )
    }
}

fn main() {
    assert!(CalcOperation::Multiply > CalcOperation::Divide);
    assert!(CalcOperation::Divide > CalcOperation::Add);
    assert!(CalcOperation::Add > CalcOperation::Subtract);
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(300.0), px(400.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| Calculator {
                        state: String::new(),
                        is_op: false,
                        num_has_decimal: false,
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
