// Added by Socratics, 2026. See MODIFICATIONS.md.
//! What layout takes from a table style's own cell formatting (shading, vertical alignment), its
//! partial cell margins, and shading turned off in a cell or a conditional format.

use super::{Arc, DocLayout, Placed, lay, styled_table_doc};
use wordcraft_doc::props::{CellProps, HeightRule, ShadingOff, VAlign};
use wordcraft_doc::styles::{TablePart, TableStyleParts};
use wordcraft_doc::{Block, Document, Rgb, Style, StyleKind};

const GREY: Rgb = Rgb(0xD9, 0xD9, 0xD9);
const BLUE: Rgb = Rgb(0x44, 0x72, 0xC4);

fn table_style(d: &mut Document, id: &str, based_on: Option<&str>, parts: TableStyleParts) {
    Arc::make_mut(&mut d.styles).upsert(Style {
        id: id.into(),
        name: id.into(),
        kind: StyleKind::Table,
        based_on: based_on.map(str::to_string),
        table: Some(parts),
        ..Default::default()
    });
}

fn off() -> ShadingOff {
    ShadingOff { attrs: vec![("w:val".into(), "clear".into()), ("w:color".into(), "auto".into()), ("w:fill".into(), "auto".into())] }
}

/// The fill colour drawn in cell (row, col) of the table, if any.
fn cell_fill(l: &DocLayout, row: usize, col: usize) -> Option<Rgb> {
    let items = &l.pages[0].items;
    let cell = items
        .iter()
        .find_map(|i| match i {
            Placed::Cell { rect, row: r, cell: c, .. } if *r == row && *c == col => Some(*rect),
            _ => None,
        })
        .expect("the cell");
    items.iter().find_map(|i| match i {
        Placed::Fill { rect, color } if (rect.x - cell.x).abs() < 1.0 && (rect.y - cell.y).abs() < 1.0 && (rect.w - cell.w).abs() < 2.0 => {
            Some(*color)
        }
        _ => None,
    })
}

/// A two-row table in style `Shaded`: every cell shaded grey by the style's own `w:tcPr`, the
/// header row blue.
fn shaded() -> Document {
    let mut d = styled_table_doc(Some("Shaded"), 2);
    table_style(
        &mut d,
        "Shaded",
        None,
        TableStyleParts {
            cell: Some(Box::new(CellProps { shading: Some(GREY), ..Default::default() })),
            header_fill: Some(BLUE),
            ..Default::default()
        },
    );
    let Block::Table(t) = Arc::make_mut(&mut d.body[1]) else { panic!("a table") };
    t.props.look.header_row = true;
    d
}

#[test]
fn a_table_styles_own_cell_shading_fills_every_cell() {
    crate::test_fonts();
    let l = lay(&shaded());
    assert_eq!(cell_fill(&l, 0, 0), Some(BLUE), "the header row's format over it");
    assert_eq!(cell_fill(&l, 1, 0), Some(GREY));
    assert_eq!(cell_fill(&l, 1, 1), Some(GREY));
}

#[test]
fn a_cell_turning_shading_off_has_no_fill() {
    crate::test_fonts();
    let mut d = shaded();
    let Block::Table(t) = Arc::make_mut(&mut d.body[1]) else { panic!("a table") };
    t.rows[0].cells[0].props.shading_off = Some(Box::new(off()));
    t.rows[1].cells[1].props.shading_off = Some(Box::new(off()));
    let l = lay(&d);
    assert_eq!(cell_fill(&l, 0, 0), None, "over the header row's");
    assert_eq!(cell_fill(&l, 1, 1), None, "over the style's own");
    assert_eq!(cell_fill(&l, 0, 1), Some(BLUE));
    assert_eq!(cell_fill(&l, 1, 0), Some(GREY));
}

#[test]
fn a_conditional_format_turning_shading_off_has_no_fill() {
    crate::test_fonts();
    let mut d = shaded();
    let mut parts = TableStyleParts::default();
    parts.part_shading_off.insert(TablePart::FirstRow, off());
    table_style(&mut d, "NoHdr", Some("Shaded"), parts);
    let Block::Table(t) = Arc::make_mut(&mut d.body[1]) else { panic!("a table") };
    t.props.style = Some("NoHdr".into());
    let l = lay(&d);
    assert_eq!(cell_fill(&l, 0, 0), None, "the header row's shading turned off");
    assert_eq!(cell_fill(&l, 1, 0), Some(GREY));
}

#[test]
fn a_table_styles_own_vertical_alignment_places_the_text() {
    crate::test_fonts();
    let text_y = |valign: Option<VAlign>| {
        let mut d = styled_table_doc(Some("Tall"), 1);
        table_style(&mut d, "Tall", None, TableStyleParts { cell: Some(Box::new(CellProps { valign, ..Default::default() })), ..Default::default() });
        let Block::Table(t) = Arc::make_mut(&mut d.body[1]) else { panic!("a table") };
        t.rows[0].props.height = Some(120.0);
        t.rows[0].props.height_rule = HeightRule::Exact;
        let l = lay(&d);
        l.pages[0]
            .items
            .iter()
            .find_map(|i| if let Placed::Lines { path, y, .. } = i { (path.0 == vec![1, 0, 0, 0]).then_some(*y) } else { None })
            .unwrap()
    };
    let (top, center, bottom) = (text_y(None), text_y(Some(VAlign::Center)), text_y(Some(VAlign::Bottom)));
    assert!(center > top + 20.0 && bottom > center + 20.0, "top {top}, center {center}, bottom {bottom}");
}

#[test]
fn a_table_style_inherits_the_margins_its_partial_cell_margins_leave_out() {
    crate::test_fonts();
    let mut d = styled_table_doc(Some("Pad"), 1);
    table_style(&mut d, "Base", None, TableStyleParts { cell_margins: Some([5.0; 4]), ..Default::default() });
    table_style(&mut d, "Pad", Some("Base"), TableStyleParts { cell_margin_sides: Some([None, Some(10.0), None, None]), ..Default::default() });
    let Block::Table(t) = &*d.body[1] else { panic!("a table") };
    assert_eq!(crate::cell_margins(&d, t, 0, 0), [5.0, 10.0, 5.0, 5.0]);
    // An empty one inherits every side.
    table_style(&mut d, "Pad", Some("Base"), TableStyleParts { cell_margin_sides: Some([None; 4]), ..Default::default() });
    let Block::Table(t) = &*d.body[1] else { panic!("a table") };
    assert_eq!(crate::cell_margins(&d, t, 0, 0), [5.0; 4]);
}
