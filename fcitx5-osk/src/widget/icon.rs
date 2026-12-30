use std::sync::LazyLock;

use iced::{
    Color, Element, Length, Rectangle, Size,
    advanced::{
        Layout, Widget, layout, renderer,
        svg::{Handle as SvgHandle, Renderer as SvgRenderer, Svg as SvgPrimitive},
        widget::Tree,
    },
    mouse::Cursor,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Globe,
    Settings,
    HideKeyboard,
    QuickAction,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Backspace,
    Enter,
    Shift,
    ShiftActive,
    CapsLock,
    Tab,
    Super,
    ArrowLeft,
    ArrowUp,
    ArrowDown,
    ArrowRight,
    Check,
}

macro_rules! icon_handle {
    ($name:ident, $body:literal) => {
        static $name: LazyLock<SvgHandle> = LazyLock::new(|| {
            SvgHandle::from_memory(
                concat!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">"##,
                    $body,
                    r#"</svg>"#
                )
                .as_bytes(),
            )
        });
    };
}

icon_handle!(
    GLOBE_SVG,
    r#"<circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/><path d="M12 3a13.5 13.5 0 0 1 0 18a13.5 13.5 0 0 1 0-18z"/>"#
);
icon_handle!(
    SETTINGS_SVG,
    r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>"#
);
icon_handle!(
    HIDE_KEYBOARD_SVG,
    r#"<rect x="2.5" y="4.5" width="19" height="10.5" rx="2"/><path d="M6.5 8.5h1M10 8.5h1M13.5 8.5h1M17 8.5h.5M8 11.8h8"/><path d="M9 18.5l3 3 3-3"/>"#
);
icon_handle!(
    QUICK_ACTION_SVG,
    r#"<path d="M13 2.5L4.5 13h6.5l-1 8.5L19.5 11H13l0-8.5z"/>"#
);
icon_handle!(CHEVRON_LEFT_SVG, r#"<path d="M15 6l-6 6 6 6"/>"#);
icon_handle!(CHEVRON_RIGHT_SVG, r#"<path d="M9 6l6 6-6 6"/>"#);
icon_handle!(CHEVRON_DOWN_SVG, r#"<path d="M6 9l6 6 6-6"/>"#);
icon_handle!(CHEVRON_UP_SVG, r#"<path d="M6 15l6-6 6 6"/>"#);
icon_handle!(
    BACKSPACE_SVG,
    r#"<path d="M21 6H9l-6 6 6 6h12a1 1 0 0 0 1-1V7a1 1 0 0 0-1-1z"/><path d="M16.5 9.5l-5 5M11.5 9.5l5 5"/>"#
);
icon_handle!(
    ENTER_SVG,
    r#"<path d="M19 6v6a2 2 0 0 1-2 2H6"/><path d="M10 10l-4 4 4 4"/>"#
);
icon_handle!(
    SHIFT_SVG,
    r#"<path d="M12 4l8 8h-4.5v7.5h-7V12H4z"/>"#
);
static SHIFT_ACTIVE_SVG: LazyLock<SvgHandle> = LazyLock::new(|| {
    SvgHandle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#ffffff" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4l8 8h-4.5v7.5h-7V12H4z"/></svg>"##,
    )
});
icon_handle!(
    CAPS_LOCK_SVG,
    r#"<path d="M12 3.5l7.5 7.5h-4v5h-7v-5h-4z"/><path d="M8.5 19.5h7"/>"#
);
icon_handle!(
    TAB_SVG,
    r#"<path d="M4 12h12"/><path d="M11.5 7.5L16 12l-4.5 4.5"/><path d="M19.5 6.5v11"/>"#
);
icon_handle!(
    SUPER_SVG,
    r#"<rect x="4" y="4" width="6.5" height="6.5" rx="1.4"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.4"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.4"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.4"/>"#
);
icon_handle!(
    ARROW_LEFT_SVG,
    r#"<path d="M19 12H5"/><path d="M11 6l-6 6 6 6"/>"#
);
icon_handle!(
    ARROW_UP_SVG,
    r#"<path d="M12 19V5"/><path d="M6 11l6-6 6 6"/>"#
);
icon_handle!(
    ARROW_DOWN_SVG,
    r#"<path d="M12 5v14"/><path d="M6 13l6 6 6-6"/>"#
);
icon_handle!(
    ARROW_RIGHT_SVG,
    r#"<path d="M5 12h14"/><path d="M13 6l6 6-6 6"/>"#
);
icon_handle!(CHECK_SVG, r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#);

impl IconKind {
    fn handle(self) -> SvgHandle {
        match self {
            IconKind::Globe => GLOBE_SVG.clone(),
            IconKind::Settings => SETTINGS_SVG.clone(),
            IconKind::HideKeyboard => HIDE_KEYBOARD_SVG.clone(),
            IconKind::QuickAction => QUICK_ACTION_SVG.clone(),
            IconKind::ChevronLeft => CHEVRON_LEFT_SVG.clone(),
            IconKind::ChevronRight => CHEVRON_RIGHT_SVG.clone(),
            IconKind::ChevronDown => CHEVRON_DOWN_SVG.clone(),
            IconKind::ChevronUp => CHEVRON_UP_SVG.clone(),
            IconKind::Backspace => BACKSPACE_SVG.clone(),
            IconKind::Enter => ENTER_SVG.clone(),
            IconKind::Shift => SHIFT_SVG.clone(),
            IconKind::ShiftActive => SHIFT_ACTIVE_SVG.clone(),
            IconKind::CapsLock => CAPS_LOCK_SVG.clone(),
            IconKind::Tab => TAB_SVG.clone(),
            IconKind::Super => SUPER_SVG.clone(),
            IconKind::ArrowLeft => ARROW_LEFT_SVG.clone(),
            IconKind::ArrowUp => ARROW_UP_SVG.clone(),
            IconKind::ArrowDown => ARROW_DOWN_SVG.clone(),
            IconKind::ArrowRight => ARROW_RIGHT_SVG.clone(),
            IconKind::Check => CHECK_SVG.clone(),
        }
    }
}

/// An SVG widget that inherits `renderer_style.text_color` by default so icons inside
/// `ExtButton` / `Key` automatically track active, hover, pressed, and disabled colors.
pub struct TintSvg {
    handle: SvgHandle,
    width: Length,
    height: Length,
    color: Option<Color>,
}

impl TintSvg {
    pub fn new(handle: SvgHandle, width: impl Into<Length>, height: impl Into<Length>) -> Self {
        Self {
            handle,
            width: width.into(),
            height: height.into(),
            color: None,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for TintSvg
where
    Renderer: SvgRenderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(self.width, self.height, Size::ZERO))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        renderer_style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: Cursor,
        viewport: &Rectangle,
    ) {
        let color = self.color.unwrap_or(renderer_style.text_color);
        renderer.draw_svg(
            SvgPrimitive::new(self.handle.clone()).color(color),
            layout.bounds(),
            *viewport,
        );
    }
}

impl<'a, Message, Theme, Renderer> From<TintSvg> for Element<'a, Message, Theme, Renderer>
where
    Renderer: SvgRenderer + 'a,
{
    fn from(widget: TintSvg) -> Self {
        Element::new(widget)
    }
}

pub fn icon<'a, Message: 'a>(kind: IconKind, size: f32) -> Element<'a, Message> {
    TintSvg::new(kind.handle(), size, size).into()
}

pub fn icon_colored<'a, Message: 'a>(kind: IconKind, size: f32, color: Color) -> Element<'a, Message> {
    TintSvg::new(kind.handle(), size, size).color(color).into()
}
