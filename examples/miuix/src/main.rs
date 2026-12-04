//! A gallery of the Miuix redesign applied to every built-in iced widget.
//!
//! Run it with:
//!
//! ```text
//! cargo run -p miuix
//! ```
//!
//! Set `MIUIX_CAPTURE` to a file path to save a screenshot automatically.

use iced::widget::{
    button, checkbox, column, combo_box, Column, container, markdown, pane_grid, pick_list, progress_bar,
    qr_code, radio, row, rule, scrollable, slider, space, svg, table, text, text_editor, text_input,
    toggler, vertical_slider,
};
use iced::window::screenshot::Screenshot;
use iced::window;
use iced::{
    Center, Color, Element, Fill, Font, Length, Padding, Right, Subscription, Task, Theme, Widget,
};

const LANGUAGES: &[&str] = &["简体中文", "English", "日本語"];
const FRUITS: &[&str] = &["Apple", "Banana", "Blueberry", "Cherry", "Mango"];

const ROWS: &[(&str, &str)] = &[
    ("Button", "Active"),
    ("Text input", "Focused"),
    ("Toggler", "On"),
    ("Slider", "0.62"),
    ("Menu", "Closed"),
];

const ICON: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#3482FF" stroke-width="1.8" stroke-linecap="round"><path d="M4 12a8 8 0 0 1 14-5.3"/><path d="M18 4v4h-4"/><path d="M20 12a8 8 0 0 1-14 5.3"/><path d="M6 20v-4h4"/></svg>"##;

const MARKDOWN: &str = r#"## Miuix for iced

A calm, **content-first** component language: a single accent, soft containers and generous radii.

> Surfaces are large, borders are quiet, and emphasis is reserved for action.

`Theme::MiuixLight` and `Theme::MiuixDark` re-style every built-in widget.

- Buttons are 16px rounded pills
- Inputs sit on the `input` surface
- Menus float on a 28px shadow

[Docs](https://iced.rs)
"#;

type Elm<'a> = Element<'a, Message>;

fn main() -> iced::Result {
    iced::application(Gallery::new, Gallery::update, Gallery::view)
        .title("iced × Miuix")
        .window_size((1280.0, 960.0))
        .theme(Gallery::theme)
        .subscription(Gallery::subscription)
        .run()
}

struct Gallery {
    theme: Theme,
    frames: u32,
    captured: bool,
    capture_path: Option<String>,

    toggler: bool,
    checkbox_a: bool,
    checkbox_b: bool,
    choice: Option<Choice>,
    slider: f32,
    vertical_slider: f32,

    name: String,
    search: String,
    editor: text_editor::Content,

    fruits: combo_box::State<String>,
    fruit: Option<String>,
    languages: Vec<String>,
    language: Option<String>,

    panes: pane_grid::State<&'static str>,

    qr: qr_code::Data,
    markdown: markdown::Content,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Compact,
    Regular,
    Comfortable,
}

#[derive(Debug, Clone)]
enum Message {
    SetLight,
    SetDark,
    Toggle(bool),
    CheckA(bool),
    CheckB(bool),
    Radio(Choice),
    Slider(f32),
    VerticalSlider(f32),
    Name(String),
    Search(String),
    Edit(text_editor::Action),
    Fruit(String),
    Language(String),
    Link(markdown::Uri),
    Frame,
    Screenshotted(Screenshot),
    Saved(Result<String, String>),
    Closed,
    Noop,
}

impl Gallery {
    fn new() -> Self {
        let (mut panes, main) = pane_grid::State::new("Canvas");
        let _ = panes.split(pane_grid::Axis::Vertical, main, "Inspector");

        Self {
            theme: if std::env::var("MIUIX_DARK").is_ok() {
                Theme::MiuixDark
            } else {
                Theme::MiuixLight
            },
            frames: 0,
            captured: false,
            capture_path: std::env::var("MIUIX_CAPTURE").ok(),

            toggler: true,
            checkbox_a: true,
            checkbox_b: false,
            choice: Some(Choice::Regular),
            slider: 0.62,
            vertical_slider: 0.35,

            name: "Miui Design".to_owned(),
            search: String::new(),
            editor: text_editor::Content::with_text(
                "The design system is not a skin.\nIt is the shortest path between intent and action.",
            ),

            fruits: combo_box::State::new(FRUITS.iter().map(|fruit| fruit.to_string()).collect()),
            fruit: Some("Blueberry".to_owned()),
            languages: LANGUAGES.iter().map(|language| language.to_string()).collect(),
            language: Some("简体中文".to_owned()),

            panes,

            qr: qr_code::Data::new("https://iced.rs").expect("valid QR data"),
            markdown: markdown::Content::parse(MARKDOWN),
        }
    }

    fn theme(&self) -> Theme {
        self.theme.clone()
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.capture_path.is_some() && !self.captured {
            window::frames().map(|_| Message::Frame)
        } else {
            Subscription::none()
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetLight => self.theme = Theme::MiuixLight,
            Message::SetDark => self.theme = Theme::MiuixDark,
            Message::Toggle(value) => self.toggler = value,
            Message::CheckA(value) => self.checkbox_a = value,
            Message::CheckB(value) => self.checkbox_b = value,
            Message::Radio(choice) => self.choice = Some(choice),
            Message::Slider(value) => self.slider = value,
            Message::VerticalSlider(value) => self.vertical_slider = value,
            Message::Name(value) => self.name = value,
            Message::Search(value) => self.search = value,
            Message::Edit(action) => {
                self.editor.perform(action);
            }
            Message::Fruit(value) => self.fruit = Some(value),
            Message::Language(value) => self.language = Some(value),
            Message::Link(url) => {
                let _ = url;
            }
            Message::Frame => {
                self.frames += 1;

                if self.frames == 45 && !self.captured {
                    self.captured = true;

                    return window::latest()
                        .and_then(window::screenshot)
                        .map(Message::Screenshotted);
                }
            }
            Message::Screenshotted(screenshot) => {
                if let Some(path) = self.capture_path.clone() {
                    return Task::perform(save(screenshot, path), Message::Saved);
                }
            }
            Message::Saved(result) => {
                match result {
                    Ok(path) => println!("saved {path}"),
                    Err(error) => eprintln!("could not save screenshot: {error}"),
                }

                return window::latest()
                    .and_then(window::close)
                    .map(|_: ()| Message::Closed);
            }
            Message::Closed | Message::Noop => {}
        }

        Task::none()
    }

    fn view(&self) -> Elm<'_> {
        let tokens = self.theme.miuix().expect("Miuix theme").clone();

        let header = row![
            column![
                text("iced × Miuix").size(34),
                text("A HyperOS-flavoured redesign of every built-in iced widget")
                    .size(14)
                    .color(tokens.text_summary),
            ]
            .spacing(6),
            space().width(Fill),
            row![
                theme_button("Light", !tokens.is_dark, Message::SetLight),
                theme_button("Dark", tokens.is_dark, Message::SetDark),
            ]
            .spacing(8),
        ]
        .align_y(Center);

        let buttons = row![
            button(text("Primary")).style(button::primary).on_press(Message::Noop),
            button(text("Secondary")).style(button::secondary).on_press(Message::Noop),
            button(text("Success")).style(button::success).on_press(Message::Noop),
            button(text("Warning")).style(button::warning).on_press(Message::Noop),
            button(text("Danger")).style(button::danger).on_press(Message::Noop),
            button(text("Text")).style(button::text).on_press(Message::Noop),
            button(text("Subtle")).style(button::subtle).on_press(Message::Noop),
            button(text("Disabled")).style(button::primary),
        ]
        .spacing(12)
        .wrap();

        let disabled = row![
            button(text("Primary")).style(button::primary),
            button(text("Secondary")).style(button::secondary),
        ]
        .spacing(12);

        let inputs = column![
            row![
                field("Name", text_input("Your name", &self.name).on_input(Message::Name)),
                field(
                    "Search",
                    text_input("Search components…", &self.search).on_input(Message::Search)
                ),
            ]
            .spacing(16),
            field(
                "Notes",
                text_editor(&self.editor)
                    .placeholder("Write something…")
                    .height(120)
                    .on_action(Message::Edit)
            ),
            row![
                field(
                    "Pick list",
                    pick_list(
                        self.language.clone(),
                        self.languages.as_slice(),
                        |language: &String| language.clone(),
                    )
                    .on_select(Message::Language)
                ),
                field(
                    "Combo box",
                    combo_box(
                        &self.fruits,
                        "Choose a fruit",
                        self.fruit.as_ref(),
                        Message::Fruit
                    )
                ),
            ]
            .spacing(16),
        ]
        .spacing(16);

        let selection = row![
            column![
                text("Checkbox").size(13).color(tokens.text_summary),
                checkbox(self.checkbox_a)
                    .label("Sync across devices")
                    .on_toggle(Message::CheckA),
                checkbox(self.checkbox_b)
                    .label("Reduce motion")
                    .on_toggle(Message::CheckB),
            ]
            .spacing(14)
            .width(Fill),
            column![
                text("Radio").size(13).color(tokens.text_summary),
                radio("Compact", Choice::Compact, self.choice, Message::Radio),
                radio("Regular", Choice::Regular, self.choice, Message::Radio),
                radio(
                    "Comfortable",
                    Choice::Comfortable,
                    self.choice,
                    Message::Radio
                ),
            ]
            .spacing(14)
            .width(Fill),
            column![
                text("Toggler").size(13).color(tokens.text_summary),
                toggler(self.toggler)
                    .label("Dark mode")
                    .on_toggle(Message::Toggle),
                toggler(false).label("Disabled"),
            ]
            .spacing(16)
            .width(Fill),
        ]
        .spacing(32);

        let sliders = row![
            column![
                text("Slider").size(13).color(tokens.text_summary),
                slider(0.0..=1.0, self.slider, Message::Slider).step(0.01),
            ]
            .spacing(10)
            .width(Fill),
            column![
                text("Vertical").size(13).color(tokens.text_summary),
                container(
                    vertical_slider(0.0..=1.0, self.vertical_slider, Message::VerticalSlider)
                        .step(0.01)
                        .height(96)
                )
                .height(96),
            ]
            .spacing(10),
        ]
        .spacing(24);

        let data_table = table(
            [
                table::column(text("Component").size(13), |row: &(&str, &str)| text(row.0)),
                table::column(text("State").size(13), |row: &(&str, &str)| text(row.1))
                    .align_x(Right),
            ],
            ROWS,
        )
        .padding_x(4)
        .padding_y(14)
        .separator_y(1);

        let list = column![
            list_row("Surface", "16px radius"),
            list_row("Menu", "12px radius"),
            list_row("Dialog", "32px radius"),
            list_row("Pill", "999px radius"),
        ]
        .spacing(0);

        let feedback = column![
            row![
                text("Primary").size(13).color(tokens.text_summary).width(72),
                progress_bar(0.0..=1.0, self.slider).style(progress_bar::primary),
            ]
            .spacing(16)
            .align_y(Center),
            row![
                text("Success").size(13).color(tokens.text_summary).width(72),
                progress_bar(0.0..=1.0, 0.78).style(progress_bar::success),
            ]
            .spacing(16)
            .align_y(Center),
            rule::horizontal(1),
            row![
                tag("Capsule", tokens.tertiary_container, tokens.on_tertiary_container),
                tag("Neutral", tokens.surface_container, tokens.text_secondary),
                tag("Danger", tokens.error, tokens.on_primary),
            ]
            .spacing(8)
            .wrap(),
        ]
        .spacing(18);

        let markdown_view: Elm<'_> = markdown::view(
            self.markdown.items(),
            markdown::Settings::with_text_size(15),
            self.theme.clone(),
        )
        .map(Message::Link)
        .boxed();

        let qr: Elm<'_> = qr_code(&self.qr).cell_size(5).boxed();
        let icon: Elm<'_> = svg(svg::Handle::from_memory(ICON)).width(40).height(40).boxed();

        let media = row![
            column![
                text("QR code").size(13).color(tokens.text_summary),
                qr,
                icon,
            ]
            .spacing(12)
            .align_x(Center)
            .width(Length::Fixed(150.0)),
            container(markdown_view).width(Fill),
        ]
        .spacing(24);

        let panes = pane_grid::PaneGrid::new(&self.panes, |_pane, name, _maximized| {
            pane_grid::Content::new(
                container(
                    column![
                        text("Pane").size(12).color(tokens.text_summary),
                        text(*name).size(15),
                    ]
                    .spacing(6),
                )
                .padding(18)
                .width(Fill),
            )
            .style(move |_theme: &Theme| container::Style {
                text_color: Some(tokens.text),
                background: Some(iced::Background::Color(tokens.surface_container)),
                border: iced::border::rounded(12.0),
                ..container::Style::default()
            })
        })
        .spacing(8)
        .width(Fill)
        .height(140);

        let surfaces = row![
            container(
                column![
                    text("Card").size(15),
                    text("16px · elevation").size(12).color(tokens.text_summary),
                ]
                .spacing(4)
            )
            .padding(20)
            .width(Fill)
            .height(104)
            .style(|_theme: &Theme| container::card(&self.theme)),
            container(
                column![
                    text("Dialog").size(15),
                    text("32px · scrim").size(12).color(tokens.text_summary),
                ]
                .spacing(4)
            )
            .padding(20)
            .width(Fill)
            .height(104)
            .style(|_theme: &Theme| container::dialog(&self.theme)),
            container(
                column![
                    text("Sheet").size(15),
                    text("28px top · bottom").size(12).color(tokens.text_summary),
                ]
                .spacing(4)
            )
            .padding(20)
            .width(Fill)
            .height(104)
            .style(|_theme: &Theme| container::sheet(&self.theme)),
            container(
                column![
                    text("Tooltip").size(15),
                    text("inverse surface")
                        .size(12)
                        .color(Color::WHITE.scale_alpha(0.72)),
                ]
                .spacing(4)
            )
            .padding(20)
            .width(Fill)
            .height(104)
            .style(|_theme: &Theme| container::tooltip(&self.theme)),
        ]
        .spacing(16);

        let section = std::env::var("MIUIX_SECTION").unwrap_or_default();
        let show_top = section != "bottom" && section != "media";
        let show_bottom = section != "top" && section != "media";
        let show_media = section == "media" || section.is_empty();

        let mut sections = Vec::new();

        if show_top {
            sections.push(header.boxed());
            sections.push(card(
                "BUTTONS",
                "按钮 · 胶囊形 / 16px 圆角 · 40px 高",
                column![buttons, disabled].spacing(14),
                &tokens,
            ));
            sections.push(card(
                "INPUTS",
                "输入 · input 填充 / 聚焦 2px 主色",
                inputs,
                &tokens,
            ));
        }

        if show_bottom {
            sections.push(card(
                "SELECTION",
                "选择 · 26px 控件 / 49×28 开关 / 20px 滑块",
                column![selection, sliders].spacing(28),
                &tokens,
            ));
            sections.push(
                row![
                    card(
                        "DATA",
                        "数据 · 表格与列表",
                        column![data_table, list].spacing(8),
                        &tokens
                    ),
                    card("FEEDBACK", "反馈 · 进度、分隔与标签", feedback, &tokens),
                ]
                .spacing(20)
                .boxed(),
            );
        }

        if show_media {
            sections.push(card("MEDIA", "媒体 · QR、SVG 与 Markdown", media, &tokens));
            sections.push(card("PANE GRID", "分栏 · 8px 间隔 / 12px 圆角", panes, &tokens));
            sections.push(card(
                "SURFACES",
                "容器 · 卡片 / 对话框 / 底部面板 / 提示",
                surfaces,
                &tokens,
            ));
            sections.push(
                container(
                    text("Miuix · iced component redesign")
                        .size(12)
                        .color(tokens.text_variant),
                )
                .padding(Padding::from([8, 0]))
                .boxed(),
            );
        }

        let content: Elm<'_> = Column::with_children(sections)
            .spacing(20)
            .width(Fill)
            .boxed();

        container(scrollable(content).spacing(20))
            .padding(Padding::from([32, 40]))
            .width(Fill)
            .height(Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(iced::Background::Color(tokens.background)),
                ..container::Style::default()
            })
            .boxed()
    }
}

fn theme_button<'a>(label: &'a str, active: bool, message: Message) -> Elm<'a> {
    button(text(label).size(14))
        .padding(Padding::from([8, 16]))
        .style(move |theme: &Theme, status| {
            if active {
                button::primary(theme, status)
            } else {
                button::secondary(theme, status)
            }
        })
        .on_press(message)
        .boxed()
}

fn field<'a, W>(label: &'a str, content: W) -> Elm<'a>
where
    W: Widget<Message, Theme, iced::Renderer> + 'a,
{
    let label: Elm<'a> = text(label)
        .size(13)
        .color(Color::from_rgb8(0x95, 0x95, 0x95))
        .boxed();
    let content: Elm<'a> = content.boxed();

    column![label, content].spacing(8).width(Fill).boxed()
}

fn card<'a, W>(
    title: &'a str,
    subtitle: &'a str,
    content: W,
    tokens: &iced::theme::miuix::Tokens,
) -> Elm<'a>
where
    W: Widget<Message, Theme, iced::Renderer> + 'a,
{
    let title: Elm<'a> = text(title)
        .size(12)
        .font(Font {
            weight: iced::font::Weight::Semibold,
            ..Font::DEFAULT
        })
        .color(tokens.text_variant)
        .boxed();
    let subtitle: Elm<'a> = text(subtitle).size(13).color(tokens.text_summary).boxed();
    let content: Elm<'a> = content.boxed();

    container(
        column![column![title, subtitle].spacing(6), content].spacing(20),
    )
    .padding(24)
    .width(Fill)
    .style(container::rounded_box)
    .boxed()
}

fn list_row<'a>(name: &'a str, value: &'a str) -> Elm<'a> {
    let name: Elm<'a> = text(name).size(15).boxed();
    let value: Elm<'a> = text(value)
        .size(13)
        .color(Color::from_rgb8(0x95, 0x95, 0x95))
        .boxed();

    container(row![name, space().width(Fill), value].align_y(Center))
        .padding(Padding::from([12, 4]))
        .width(Fill)
        .style(|_theme: &Theme| container::Style::default())
        .boxed()
}

fn tag<'a>(label: &'a str, background: Color, text_color: Color) -> Elm<'a> {
    container(text(label).size(13).color(text_color))
        .padding(Padding::from([6, 12]))
        .style(move |_theme: &Theme| container::Style {
            background: Some(iced::Background::Color(background)),
            border: iced::border::rounded(999.0),
            ..container::Style::default()
        })
        .boxed()
}

async fn save(screenshot: Screenshot, path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        image::save_buffer(
            &path,
            &screenshot.rgba,
            screenshot.size.width,
            screenshot.size.height,
            image::ColorType::Rgba8,
        )
        .map(|_| path)
        .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}





