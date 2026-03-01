/// # バージョン0.0.0のロード実装
/// 最新バージョンのファイル形式の解析をここに集約

use cairo::*;
use pango::*;
use pangocairo::*;
use anyhow::Result;
use std::path::Path;
use crate::model::{ProjectData, ScriptLine, KindScriptLine, Character, Chapter};

const FONT_PATH: &str = "C:\\Windows\\Fonts\\BIZ-UDMinchoM.ttc";
const A4_WIDTH_MM: f64 = 210.0;
const A4_HEIGHT_MM: f64 = 297.0;
const MM_TO_PT: f64 = 2.834645669;
const MARGIN_PERCENT: f64 = 0.05;

const FONT_SIZE_TITLE: i32 = 36;
const FONT_SIZE_BODY: i32 = 12;
const FONT_SIZE_DETAIL: i32 = 8;

/// バージョン0.0.0のプロジェクトデータをPDF形式で出力する
pub fn export_latest_version(data: &ProjectData, path: &str) -> Result<()> {
    let width_pt = A4_WIDTH_MM * MM_TO_PT;
    let height_pt = A4_HEIGHT_MM * MM_TO_PT;

    let surface = PdfSurface::new(width_pt, height_pt, path)?;
    let cr = Context::new(&surface)?;

    cr.set_source_rgb(0.0, 0.0, 0.0);

    let layout = create_pango_layout(&cr)?;

    let mut page_num = 1;
    let mut total_pages = count_total_pages(data);

    // Page 1: Scenario
    render_scenario_page(&cr, &layout, data, page_num, total_pages)?;
    page_num += 1;
    cr.show_page();

    // Pages: Characters
    let mut current_y = get_top_margin(height_pt);
    for character in &data.characters.characters {
        if current_y + 80.0 > height_pt - get_bottom_margin(height_pt) {
            page_num += 1;
            cr.show_page();
            current_y = get_top_margin(height_pt);
        }
        current_y = render_character(&cr, &layout, character, current_y, width_pt, height_pt, page_num, total_pages)?;
        current_y += 12.0; // Space between characters
    }

    page_num += 1;
    cr.show_page();

    // Pages: Script by Chapter
    for chapter in &data.chapters.chapters {
        if chapter.used {
            page_num = render_chapter_page(&cr, &layout, data, chapter, page_num, total_pages, width_pt, height_pt)?;
        }
    }

    surface.finish();
    Ok(())
}

fn create_pango_layout(cr: &Context) -> Result<pango::Layout> {
    let layout = pangocairo::create_layout(cr);
    Ok(layout)
}

fn render_scenario_page(
    cr: &Context,
    layout: &pango::Layout,
    data: &ProjectData,
    page_num: u32,
    total_pages: u32,
) -> Result<()> {
    let width_pt = A4_WIDTH_MM * MM_TO_PT;
    let height_pt = A4_HEIGHT_MM * MM_TO_PT;
    let left_margin = get_left_margin(width_pt);
    let top_margin = get_top_margin(height_pt);

    cr.set_source_rgb(1.0, 1.0, 1.0);
    cr.paint();
    cr.set_source_rgb(0.0, 0.0, 0.0);

    // Title: Scenario name
    cr.move_to(left_margin, top_margin);
    set_font_size_pango(layout, FONT_SIZE_TITLE);
    layout.set_text(&data.scenario.title);
    pangocairo::show_layout(cr, layout);

    let mut current_y = top_margin + 50.0;

    // Author
    cr.move_to(left_margin, current_y);
    set_font_size_pango(layout, FONT_SIZE_BODY);
    layout.set_text(&format!("作者: {}", data.scenario.author));
    pangocairo::show_layout(cr, layout);
    current_y += 20.0;

    // Simple description
    cr.move_to(left_margin, current_y);
    set_font_size_pango(layout, FONT_SIZE_BODY);
    layout.set_text(&data.scenario.simple_description);
    pangocairo::show_layout(cr, layout);
    current_y += 20.0;

    // Detailed description
    cr.move_to(left_margin, current_y);
    set_font_size_pango(layout, FONT_SIZE_DETAIL);
    layout.set_text(&data.scenario.detailed_description);
    pangocairo::show_layout(cr, layout);

    // Page number
    render_page_number(cr, layout, width_pt, height_pt, page_num, total_pages);

    Ok(())
}

fn render_character(
    cr: &Context,
    layout: &pango::Layout,
    character: &Character,
    start_y: f64,
    width_pt: f64,
    height_pt: f64,
    page_num: u32,
    total_pages: u32,
) -> Result<f64> {
    let left_margin = get_left_margin(width_pt);

    // Character name (bold)
    cr.move_to(left_margin, start_y);
    set_font_size_pango(layout, FONT_SIZE_BODY);
    set_font_bold(layout, true);
    layout.set_text(&character.name);
    pangocairo::show_layout(cr, layout);
    set_font_bold(layout, false);

    let mut current_y = start_y + 16.0;

    // Actor
    cr.move_to(left_margin + 14.0, current_y);
    set_font_size_pango(layout, FONT_SIZE_BODY);
    layout.set_text(&format!("役者: {}", character.actor));
    pangocairo::show_layout(cr, layout);
    current_y += 14.0;

    // Simple description
    cr.move_to(left_margin + 14.0, current_y);
    set_font_size_pango(layout, FONT_SIZE_BODY);
    layout.set_text(&character.simple_description);
    pangocairo::show_layout(cr, layout);
    current_y += 14.0;

    // Detailed description
    cr.move_to(left_margin + 14.0, current_y);
    set_font_size_pango(layout, FONT_SIZE_DETAIL);
    layout.set_text(&character.detailed_description);
    pangocairo::show_layout(cr, layout);
    current_y += 12.0;

    Ok(current_y)
}

fn render_chapter_page(
    cr: &Context,
    layout: &pango::Layout,
    data: &ProjectData,
    chapter: &Chapter,
    mut page_num: u32,
    total_pages: u32,
    width_pt: f64,
    height_pt: f64,
) -> Result<u32> {
    let left_margin = get_left_margin(width_pt);
    let top_margin = get_top_margin(height_pt);
    let content_height = height_pt - get_top_margin(height_pt) - get_bottom_margin(height_pt);
    let upper_height = content_height * 0.3;
    let lower_height = content_height * 0.7;

    cr.set_source_rgb(1.0, 1.0, 1.0);
    cr.paint();
    cr.set_source_rgb(0.0, 0.0, 0.0);

    // Chapter name (bold)
    cr.move_to(left_margin, top_margin);
    set_font_size_pango(layout, FONT_SIZE_TITLE);
    set_font_bold(layout, true);
    layout.set_text(&chapter.title);
    pangocairo::show_layout(cr, layout);
    set_font_bold(layout, false);

    let mut current_y = top_margin + 40.0;

    // Simple description
    cr.move_to(left_margin, current_y);
    set_font_size_pango(layout, FONT_SIZE_BODY);
    layout.set_text(&chapter.simple_description);
    pangocairo::show_layout(cr, layout);
    current_y += 16.0;

    // Detailed description
    cr.move_to(left_margin, current_y);
    set_font_size_pango(layout, FONT_SIZE_DETAIL);
    layout.set_text(&chapter.detailed_description);
    pangocairo::show_layout(cr, layout);

    page_num += 1;
    cr.show_page();

    // Render script lines for this chapter
    let mut dialogue_count = 0;
    let mut last_character_name = String::new();
    let mut script_y = top_margin;

    for line in &data.lines.0 {
        if let ScriptLine::Chapter(ch_line) = line {
            if ch_line.id == chapter.id {
                // Render remaining lines in this chapter
                let mut line_iter = data.lines.0.iter();
                let mut found = false;

                for remaining_line in line_iter {
                    if found {
                        match remaining_line {
                            ScriptLine::Chapter(_) => break,
                            ScriptLine::Dialogue(d) => {
                                dialogue_count += 1;

                                // Upper section: dialogue count and character
                                let upper_y = top_margin + ((dialogue_count as f64 - 1.0) * upper_height / 5.0);

                                if upper_y + upper_height > height_pt - get_bottom_margin(height_pt) {
                                    page_num += 1;
                                    cr.show_page();
                                    dialogue_count = 1;
                                    script_y = top_margin;
                                }

                                cr.move_to(left_margin, script_y);
                                set_font_size_pango(layout, FONT_SIZE_BODY);
                                layout.set_text(&format!("{}.", dialogue_count));
                                pangocairo::show_layout(cr, layout);

                                if d.text != last_character_name {
                                    cr.move_to(left_margin + 20.0, script_y);
                                    set_font_bold(layout, true);
                                    layout.set_text(&d.text);
                                    pangocairo::show_layout(cr, layout);
                                    set_font_bold(layout, false);
                                    last_character_name = d.text.clone();
                                }

                                // Lower section: dialogue text
                                cr.move_to(left_margin + 14.0, script_y + upper_height);
                                set_font_size_pango(layout, FONT_SIZE_BODY);
                                layout.set_text(&d.text);
                                pangocairo::show_layout(cr, layout);

                                script_y += upper_height + lower_height / 2.0;
                            },
                            ScriptLine::StageDirection(s) => {
                                cr.move_to(left_margin + 14.0, script_y);
                                set_font_size_pango(layout, (FONT_SIZE_BODY as f64 * 0.7) as i32);
                                set_font_italic(layout, true);
                                cr.set_source_rgb(0.4, 0.4, 0.4);
                                layout.set_text(&s.text);
                                pangocairo::show_layout(cr, layout);
                                cr.set_source_rgb(0.0, 0.0, 0.0);
                                set_font_italic(layout, false);
                                script_y += 12.0;
                            },
                            ScriptLine::Bgm(b) => {
                                cr.move_to(left_margin + 14.0, script_y);
                                set_font_size_pango(layout, (FONT_SIZE_BODY as f64 * 0.7) as i32);
                                set_font_italic(layout, true);
                                cr.set_source_rgb(0.4, 0.4, 0.4);
                                layout.set_text(&format!("BGM: {}", b.description));
                                pangocairo::show_layout(cr, layout);
                                cr.set_source_rgb(0.0, 0.0, 0.0);
                                set_font_italic(layout, false);
                                script_y += 12.0;
                            },
                            ScriptLine::Se(s) => {
                                cr.move_to(left_margin + 14.0, script_y);
                                set_font_size_pango(layout, (FONT_SIZE_BODY as f64 * 0.7) as i32);
                                set_font_italic(layout, true);
                                cr.set_source_rgb(0.4, 0.4, 0.4);
                                layout.set_text(&format!("SE: {}", s.description));
                                pangocairo::show_layout(cr, layout);
                                cr.set_source_rgb(0.0, 0.0, 0.0);
                                set_font_italic(layout, false);
                                script_y += 12.0;
                            },
                            _ => {}
                        }
                    }

                    if remaining_line.get_id() == chapter.id {
                        found = true;
                    }
                }
            }
        }
    }

    render_page_number(cr, layout, width_pt, height_pt, page_num, total_pages);

    Ok(page_num)
}

fn render_page_number(
    cr: &Context,
    layout: &pango::Layout,
    width_pt: f64,
    height_pt: f64,
    page_num: u32,
    total_pages: u32,
) {
    let left_margin = get_left_margin(width_pt);
    let bottom_margin = get_bottom_margin(height_pt);

    cr.move_to(left_margin, height_pt - bottom_margin + 5.0);
    set_font_size_pango(layout, 10);
    layout.set_text(&format!("{}/{}", page_num, total_pages));
    pangocairo::show_layout(cr, layout);
}

fn get_left_margin(width_pt: f64) -> f64 {
    width_pt * MARGIN_PERCENT
}

fn get_top_margin(height_pt: f64) -> f64 {
    height_pt * MARGIN_PERCENT
}

fn get_bottom_margin(height_pt: f64) -> f64 {
    height_pt * MARGIN_PERCENT
}

fn set_font_size_pango(layout: &pango::Layout, size: i32) {
    let mut attrs = pango::AttrList::new();
    attrs.insert(pango::Attribute::new_size(size * 1024));
    layout.set_attributes(Some(&attrs));
}

fn set_font_bold(layout: &pango::Layout, bold: bool) {
    let mut attrs = pango::AttrList::new();
    if bold {
        attrs.insert(pango::Attribute::new_weight(pango::Weight::Bold));
    }
    layout.set_attributes(Some(&attrs));
}

fn set_font_italic(layout: &pango::Layout, italic: bool) {
    let mut attrs = pango::AttrList::new();
    if italic {
        attrs.insert(pango::Attribute::new_style(pango::Style::Italic));
    }
    layout.set_attributes(Some(&attrs));
}

fn count_total_pages(data: &ProjectData) -> u32 {
    let mut count = 1; // Scenario page
    count += (data.characters.count as u32 / 3) + 1; // Character pages

    for chapter in &data.chapters.chapters {
        if chapter.used {
            count += 1; // Chapter header
            // Estimate: 5 dialogues per page
            count += ((data.lines.0.len() / 5) as u32) + 1;
        }
    }

    count
}