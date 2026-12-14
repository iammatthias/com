use gpui::prelude::*;

use gpui::{AnyElement, Bounds, PathBuilder, Pixels, Rgba, SharedString, div, point, px};

use crate::api::{Cta, LinkKind, Links, Navigate, ProjectLink};
use crate::theme::{self, Theme};

use super::render::{alpha, hairline};

const NARROW_W: f32 = 420.0;
const ICON: f32 = 17.0;
const LABEL_W: f32 = 112.0;

fn kind_label(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Live => "Live site",
        LinkKind::Demo => "Demo",
        LinkKind::App => "App",
        LinkKind::Source => "Source",
        LinkKind::Package => "Package",
        LinkKind::Docs => "Docs",
        LinkKind::Paper => "Paper",
    }
}

#[derive(Clone, Copy)]
enum Op {
    M(f32, f32),
    L(f32, f32),
    A(f32, bool, bool, f32, f32),
    Z,
}

use Op::{A, L, M, Z};

const CIRCLE: [Op; 4] = [
    M(3., 12.),
    A(9., false, true, 21., 12.),
    A(9., false, true, 3., 12.),
    Z,
];

fn glyph(kind: LinkKind) -> Vec<Op> {
    match kind {
        LinkKind::Live => [
            &CIRCLE[..],
            &[M(3., 12.), L(21., 12.)],
            &[M(12., 3.), A(14., false, true, 12., 21.)],
            &[M(12., 3.), A(14., false, false, 12., 21.)],
        ]
        .concat(),
        LinkKind::Demo => [&CIRCLE[..], &[M(10., 8.5), L(15., 12.), L(10., 15.5), Z]].concat(),
        LinkKind::App => vec![
            M(9., 2.5),
            L(15., 2.5),
            A(2., false, true, 17., 4.5),
            L(17., 19.5),
            A(2., false, true, 15., 21.5),
            L(9., 21.5),
            A(2., false, true, 7., 19.5),
            L(7., 4.5),
            A(2., false, true, 9., 2.5),
            Z,
            M(11., 18.5),
            L(13., 18.5),
        ],
        LinkKind::Source => vec![
            M(8., 7.),
            L(3., 12.),
            L(8., 17.),
            M(16., 7.),
            L(21., 12.),
            L(16., 17.),
        ],
        LinkKind::Package => vec![
            M(21., 8.),
            L(12., 3.),
            L(3., 8.),
            L(3., 16.),
            L(12., 21.),
            L(21., 16.),
            Z,
            M(3., 8.),
            L(12., 13.),
            L(21., 8.),
            M(12., 13.),
            L(12., 21.),
        ],
        LinkKind::Docs => vec![
            M(4., 4.5),
            A(1.5, false, true, 5.5, 3.),
            L(20., 3.),
            L(20., 18.),
            L(5.5, 18.),
            A(1.5, false, false, 4., 19.5),
            Z,
            M(4., 19.5),
            A(1.5, false, false, 5.5, 21.),
            L(20., 21.),
        ],
        LinkKind::Paper => vec![
            M(14., 3.),
            L(6., 3.),
            L(6., 21.),
            L(18., 21.),
            L(18., 7.),
            Z,
            M(14., 3.),
            L(14., 7.),
            L(18., 7.),
            M(9., 12.),
            L(15., 12.),
            M(9., 16.),
            L(15., 16.),
        ],
    }
}

fn paint_glyph(kind: LinkKind, bounds: Bounds<Pixels>, color: Rgba, window: &mut gpui::Window) {
    let scale = f32::from(bounds.size.width) / 24.;
    let at = |x: f32, y: f32| {
        point(
            bounds.origin.x + px(x * scale),
            bounds.origin.y + px(y * scale),
        )
    };
    let mut path = PathBuilder::stroke(px(1.75 * scale));
    for op in glyph(kind) {
        match op {
            M(x, y) => path.move_to(at(x, y)),
            L(x, y) => path.line_to(at(x, y)),
            A(r, large, sweep, x, y) => path.arc_to(
                point(px(r * scale), px(r * scale)),
                px(0.),
                large,
                sweep,
                at(x, y),
            ),
            Z => path.close(),
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn icon(kind: LinkKind, color: Rgba) -> impl IntoElement {
    div().size(px(ICON)).flex_none().child(
        gpui::canvas(
            |_, _, _| {},
            move |bounds, _, window, _| paint_glyph(kind, bounds, color, window),
        )
        .size_full(),
    )
}

pub fn button(cta: &Cta, key: &str, width: f32, nav: &Navigate, theme: &Theme) -> AnyElement {
    let (nav, href) = (nav.clone(), cta.href.clone());
    div()
        .flex()
        .child(
            div()
                .id(SharedString::from(format!("{key}:cta")))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .h(px(44.))
                .px(px(18.))
                .rounded_full()
                .bg(theme.accent)
                .text_color(theme.paper)
                .font_family(theme::SANS)
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_size(px(15.))
                .min_w_0()
                .max_w_full()
                .when(width < NARROW_W, |d| d.w_full())
                .hover_style(|s| s.opacity(0.9))
                .child(icon(cta.kind, theme.paper))
                .child(div().min_w_0().truncate().child(cta.text.clone()))
                .on_click(move |_, window, cx| nav(href.clone(), window, cx)),
        )
        .into_any_element()
}

fn row(link: &ProjectLink, id: String, narrow: bool, nav: &Navigate, theme: &Theme) -> AnyElement {
    let (nav, href, accent) = (nav.clone(), link.href.clone(), theme.accent);
    let destination = div()
        .id(SharedString::from(id))
        .cursor_pointer()
        .min_w_0()
        .flex()
        .items_baseline()
        .gap(px(4.))
        .text_color(theme.accent)
        .hover_style(move |s| s.text_color(alpha(accent, 0.75)))
        .child(div().min_w_0().truncate().child(link.destination.clone()))
        .child(div().flex_none().text_size(px(12.)).child("↗"))
        .on_click(move |_, window, cx| nav(href.clone(), window, cx));
    let name = div().text_color(theme.muted).child(kind_label(link.kind));
    let text = if narrow {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(name)
            .child(destination)
    } else {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .child(name.w(px(LABEL_W)).flex_none())
            .child(destination)
    };
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(9.))
        .child(
            div()
                .w(px(22.))
                .flex_none()
                .child(icon(link.kind, theme.ink)),
        )
        .child(text)
        .into_any_element()
}

pub fn section(links: &Links, key: &str, width: f32, nav: &Navigate, theme: &Theme) -> AnyElement {
    let narrow = width < NARROW_W;
    let mut col = div()
        .flex()
        .flex_col()
        .pt(px(16.))
        .font_family(theme::SANS)
        .text_size(px(15.))
        .line_height(px(22.))
        .child(
            div()
                .font_family(theme::DISPLAY)
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_size(px(21.))
                .line_height(px(27.))
                .pb(px(8.))
                .child("Links"),
        );
    for (g, group) in links.groups.iter().enumerate() {
        if let Some(project) = &group.project {
            col = col.child(
                div()
                    .font_family(theme::DISPLAY)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_size(px(17.))
                    .line_height(px(22.))
                    .pt(px(if g == 0 { 4. } else { 16. }))
                    .child(project.clone()),
            );
        }
        for (i, link) in group.links.iter().enumerate() {
            if i > 0 {
                col = col.child(hairline(theme));
            }
            col = col.child(row(link, format!("{key}:link{g}.{i}"), narrow, nav, theme));
        }
    }
    div()
        .flex()
        .flex_col()
        .child(hairline(theme))
        .child(col)
        .into_any_element()
}
