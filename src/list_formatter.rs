// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::prelude::TextBufferExt;
use lazy_static::lazy_static;
use regex::{escape, Regex};
use std::collections::HashMap;

lazy_static! {
    static ref BULLET_LIST_TOKENS: HashMap<&'static str, &'static str> = {
        HashMap::from([
            ("- [ ] ", "- [ ] "),
            ("- [x] ", "- [ ] "),
            ("- ", "- "),
            ("+ ", "+ "),
            ("* ", "* "),
        ])
    };
    static ref BULLET_LIST_EXPRESSION: String = {
        let mut escaped_tokens: Vec<String> = Vec::new();
        for token in BULLET_LIST_TOKENS.keys() {
            escaped_tokens.push(escape(token));
        }
        format!(r"^\s*({})", escaped_tokens.join("|"))
    };
}

/// Extend any list after a newline is inserted
pub fn process_newline(buffer: &sourceview5::Buffer) -> bool {
    let mut handled = false;

    let mark = buffer.get_insert();
    let insert_iter = buffer.iter_at_mark(&mark);

    let mut line_start = insert_iter;
    line_start.set_line_offset(0);
    let previous_line = line_start.text(&insert_iter);

    // TODO look at changing to use the GtkSourceLanguage context?
    if let Some(found_item) = check_line_for_bullet_list_item(previous_line.as_ref()) {
        handled = extend_bullet_list(buffer, found_item, &insert_iter, &line_start);
    } else if let Some((spacing, index, marker)) =
        check_line_for_ordered_list_item(previous_line.as_ref())
    {
        handled = extend_ordered_list(buffer, spacing, index, marker, &insert_iter, &line_start);
    }

    handled
}

/// Modify indentation on a line or selection with `increase` indicating whether we're adding or
/// removing indentation
pub fn handle_tab(buffer: &sourceview5::Buffer, increase: bool) {
    if let Some((mut start, mut end)) = buffer.selection_bounds() {
        start.order(&mut end);
        let multi_line = buffer.text(&start, &end, false).to_string().contains("\n");
        if multi_line {
            let mut line_iter = start;
            let mut line_mark = buffer.create_mark(None, &line_iter, false);
            let end_mark = buffer.create_mark(None, &end, false);
            while line_iter < end {
                modify_single_line_indent(buffer, &line_iter, increase, multi_line);
                line_iter = buffer.iter_at_mark(&line_mark);
                line_iter.forward_line();
                buffer.delete_mark(&line_mark);
                line_mark = buffer.create_mark(None, &line_iter, false);
                end = buffer.iter_at_mark(&end_mark);
            }
            buffer.delete_mark(&line_mark);
            buffer.delete_mark(&end_mark);
        } else {
            modify_single_line_indent(buffer, &start, increase, multi_line);
        }
    } else {
        let mark = buffer.get_insert();
        let begin = buffer.iter_at_mark(&mark);
        modify_single_line_indent(buffer, &begin, increase, false);
    }
}

fn modify_single_line_indent(
    buffer: &sourceview5::Buffer,
    location: &gtk::TextIter,
    increase: bool,
    multi_line: bool,
) {
    let mut line_start = *location;
    line_start.set_line_offset(0);
    let mut line_end = *location;
    if !line_end.ends_line() {
        line_end.forward_to_line_end();
    }
    let line_contents = buffer.text(&line_start, &line_end, false).to_string();

    // Don't process empty lines
    if multi_line && line_contents.is_empty() {
        return;
    }

    let is_list_item = check_line_for_bullet_list_item(&line_contents).is_some()
        || check_line_for_ordered_list_item(&line_contents).is_some();
    let indent_chars = if is_list_item { "  " } else { "\t" };

    if increase {
        if multi_line || is_list_item {
            buffer.insert(&mut line_start.clone(), indent_chars);
        } else {
            buffer.insert(&mut location.clone(), indent_chars);
        }
    } else if line_contents.starts_with(indent_chars) {
        let mut end_deletion = line_start;
        end_deletion.forward_chars(indent_chars.len().try_into().unwrap());
        buffer.delete(&mut line_start.clone(), &mut end_deletion.clone());
    }
}

fn check_line_for_bullet_list_item(line: &str) -> Option<&str> {
    let re = Regex::new(&BULLET_LIST_EXPRESSION).unwrap();
    if let Some(caps) = re.captures(line) {
        Some(caps.get(1).unwrap().as_str())
    } else {
        None
    }
}

fn check_line_for_ordered_list_item(line: &str) -> Option<(&str, &str, &str)> {
    let re = Regex::new(r"^(\s*)([a-zA-Z]{1}|[0-9]+)([\.\)]){1}[ ]+").unwrap();
    re.captures(line).map(|caps| {
        (
            caps.get(1).unwrap().as_str(),
            caps.get(2).unwrap().as_str(),
            caps.get(3).unwrap().as_str(),
        )
    })
}

fn extend_bullet_list(
    buffer: &sourceview5::Buffer,
    found_item: &str,
    insert_iter: &gtk::TextIter,
    line_start: &gtk::TextIter,
) -> bool {
    let previous_line = line_start.text(insert_iter).to_string();

    // If the list already continues after our newline, don't add the next item markup. Caters for
    // accidentally deleting a line break in the middle of a list and then pressing enter to revert
    // that.
    let mut cur_line_end = *insert_iter;
    if !cur_line_end.ends_line() {
        cur_line_end.forward_to_line_end();
    }
    let cur_line_text = insert_iter.text(&cur_line_end).to_string();
    if check_line_for_bullet_list_item(&cur_line_text).is_some() {
        return false;
    }

    let generate_sequence_previous_item = || -> Option<String> { Some(found_item.to_string()) };

    let empty_list_line = inserted_empty_item_at_end_of_list(
        &previous_line,
        found_item,
        line_start,
        generate_sequence_previous_item(),
    );

    if empty_list_line {
        // An empty list line has been entered, remove it from the list end
        buffer.delete(&mut line_start.clone(), &mut insert_iter.clone());
        buffer.insert_at_cursor("\n");
    } else {
        let dict_key = found_item.trim_start();
        let spacing = &found_item[0..found_item.len() - dict_key.len()];
        let token = BULLET_LIST_TOKENS[dict_key];
        let new_entry = format!("\n{spacing}{token}");
        buffer.insert_at_cursor(&new_entry);
    }
    true
}

fn extend_ordered_list(
    buffer: &sourceview5::Buffer,
    spacing: &str,
    index: &str,
    marker: &str,
    insert_iter: &gtk::TextIter,
    line_start: &gtk::TextIter,
) -> bool {
    let previous_line = line_start.text(insert_iter);

    let generate_sequence_previous_item = || -> Option<String> {
        // Verify there's more than one list item. This allows inserting lines with list start
        // tokens and nothing else.
        let previous_index = calculate_ordered_list_index(index, -1);
        previous_index.map(|index| format_ordered_list_item(spacing, index.as_str(), marker))
    };

    let empty_list_line = inserted_empty_item_at_end_of_list(
        previous_line.as_ref(),
        &format!("{spacing}{index}{marker}"),
        line_start,
        generate_sequence_previous_item(),
    );
    if empty_list_line {
        // An empty list line has been entered, remove it from the list end
        buffer.delete(&mut line_start.clone(), &mut insert_iter.clone());
        buffer.insert_at_cursor("\n");
    } else if let Some(sequence_next) = calculate_ordered_list_index(index, 1) {
        let new_entry = String::from("\n")
            + format_ordered_list_item(spacing, sequence_next.as_str(), marker).as_str();
        buffer.insert(&mut insert_iter.clone(), new_entry.as_str())
    } else {
        // Handle value of Z, ending sequence
        return false;
    }

    true
}

/// Determine whether we have inserted an empty item at the end of a list
///
/// Arguments:
///
/// * `line_text`: The full line text
/// * `matched_list_item`: Our matched list marker
/// * `previous_line_start`: The start of the previous line
/// * `sequence_previous`: Previous line's marker, if any
fn inserted_empty_item_at_end_of_list(
    line_text: &str,
    matched_list_item: &str,
    previous_line_start: &gtk::TextIter,
    sequence_previous: Option<String>,
) -> bool {
    // Check if entered line contains only the list item markup
    if line_text.trim() != matched_list_item.trim() {
        return false;
    }

    // Fetch what a previous item in the sequence would have been, for the check below. The callable
    // is used to prevent calculating this before we even know if match above will pass (while
    // sharing logic for bullet and ordered lists).
    if sequence_previous.is_none() {
        return false;
    }
    let sequence_previous = sequence_previous.unwrap();

    // Verify there's more than one list item. This allows inserting lines with list start tokens
    // and nothing else.
    let mut two_prev_start = *previous_line_start;
    two_prev_start.backward_line();
    two_prev_start.set_line_offset(0);
    let two_prev_line = two_prev_start.text(previous_line_start).to_string();
    two_prev_line.starts_with(&sequence_previous)
}

/// Generate ordered list item.
///
/// Arguments:
///
/// * `spacing`: Pre marker spacing
/// * `index`: Item index
/// * `delimiter`: The delimiter before the item text
fn format_ordered_list_item(spacing: &str, index: &str, delimiter: &str) -> String {
    format!("{spacing}{index}{delimiter} ")
}

/// Calculate an item in an ordered list sequence.
///
/// Arguments:
/// * `reference`: The element to start from, eg. "2" or "c"
/// * `direction`: The direction, 1 (down) or -1 (up)
fn calculate_ordered_list_index(reference: &str, direction: i32) -> Option<String> {
    let mut sequence_next: Option<String> = None;
    if reference.chars().all(|c| c.is_numeric()) {
        let next_num = reference.parse::<i32>().unwrap() + direction;
        if next_num > 0 {
            sequence_next = Some(next_num.to_string());
        }
    } else {
        let reference_char = reference.chars().next().unwrap();
        let uppercase_char = reference_char.to_ascii_uppercase();
        let moving_above_top_of_list = direction < 0 && uppercase_char == 'A';
        let moving_below_bottom_of_list = direction > 0 && uppercase_char == 'Z';
        if moving_above_top_of_list || moving_below_bottom_of_list {
            return None;
        }
        let mut ord: u32 = reference_char.into();
        ord = ((ord as i32) + direction) as u32;
        let next_char: char = ord.try_into().unwrap();
        sequence_next = Some(next_char.to_string());
    }
    sequence_next
}
