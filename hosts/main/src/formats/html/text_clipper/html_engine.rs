// SPDX-License-Identifier: AGPL-3.0-or-later AND MIT
// SPDX-License-Identifier for parts derived from text-clipper: MIT
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

// Copyright (c) 2016-2024 Arend van Beelen jr., Speakap B.V.

// See additional licensing details at end of file.

//! HTML tag/entity-preserving UTF-16 code-unit clipper state machine.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::indexing_slicing,
    reason = "complex HTML structure parsing logic"
)]
pub(super) fn clip_html(
    text: &str,
    max_len: usize,
    indicator: &str,
    insert_indicator_at_linebreak: bool,
    max_lines: usize,
    break_words: bool,
    image_weight: u32,
    strip_tags: Option<StripTags>,
) -> Result<String> {
    let indicator_units = encode_utf16(indicator);
    let mut units = encode_utf16(text);

    let mut num_chars = indicator_units.len();
    let mut num_lines: usize = 1;
    let image_weight_usize = usize::try_from(image_weight)
        .context("image_weight does not fit in usize")?;

    let mut tag_stack: Vec<String> = Vec::new();
    let mut i: usize = 0;
    let mut unbreakable_element_index: Option<usize> = None;

    while i < units.len() {
        let will_simplify = should_simplify_white_space(&tag_stack);
        let include_newline =
            unbreakable_element_index.is_none() && !will_simplify;
        let next_index =
            search_next_char_of_interest(&units, i, include_newline);

        let next_block_size = match next_index {
            Some(idx) => idx.saturating_sub(i),
            None => units.len().saturating_sub(i),
        };

        if unbreakable_element_index.is_none() {
            if will_simplify {
                let block_units = if next_index.is_none() {
                    &units[i..]
                } else {
                    &units[i..i.saturating_add(next_block_size)]
                };
                let mut simplified =
                    simplify_white_space(&units_to_string(block_units));

                if let Some(current_tag) = tag_stack.last() {
                    if should_strip(strip_tags.as_ref(), current_tag) {
                        let insert_space_before = i > 0
                            && units
                                .get(i.saturating_sub(1))
                                .copied()
                                .is_some_and(|u| !is_white_space(u));
                        let insert_space_after = units
                            .get(i.saturating_add(next_block_size))
                            .copied()
                            .is_some_and(|u| !is_white_space(u));

                        if !simplified.is_empty() {
                            if insert_space_before {
                                simplified = format!(" {simplified}");
                            }
                            if insert_space_after {
                                simplified.push(' ');
                            }
                        } else if insert_space_before && insert_space_after {
                            simplified = " ".to_string();
                        }

                        let simplified_units = encode_utf16(&simplified);
                        let replace_end = i.saturating_add(next_block_size);
                        units.splice(
                            i..replace_end,
                            simplified_units.iter().copied(),
                        );
                        // Length changed; next_block_size becomes simplified length.
                        let new_block_size = simplified.encode_utf16().count();
                        num_chars = num_chars.saturating_add(new_block_size);
                        if num_chars > max_len {
                            break;
                        }
                        i = i.saturating_add(new_block_size);
                    } else {
                        let simplified_len = simplified.encode_utf16().count();
                        num_chars = num_chars.saturating_add(simplified_len);
                        if num_chars > max_len {
                            break;
                        }
                        i = i.saturating_add(next_block_size);
                    }
                } else {
                    let simplified_len = simplified.encode_utf16().count();
                    num_chars = num_chars.saturating_add(simplified_len);
                    if num_chars > max_len {
                        break;
                    }
                    i = i.saturating_add(next_block_size);
                }
            } else {
                num_chars = num_chars.saturating_add(next_block_size);
                if num_chars > max_len {
                    let next_block_size_i64 = i64::try_from(next_block_size)
                        .context("next_block_size does not fit in i64")?;
                    let num_chars_i64 = i64::try_from(num_chars)
                        .context("num_chars does not fit in i64")?;
                    let max_len_i64 = i64::try_from(max_len)
                        .context("max_len does not fit in i64")?;
                    // Reason for fallback: if arithmetic overflow occurs during clip index calculation, defaulting to 0 safely resets clip position to start of string.
                    let new_i = i64::try_from(i)?
                        .checked_add(next_block_size_i64)
                        .and_then(|v| v.checked_sub(num_chars_i64))
                        .and_then(|v| v.checked_add(max_len_i64))
                        .unwrap_or(0);
                    i = usize::try_from(new_i.max(0))
                        .context("clip index does not fit in usize")?;
                    break;
                }
                i = i.saturating_add(next_block_size);
            }
        } else {
            i = i.saturating_add(next_block_size);
        }

        if next_index.is_none() {
            break;
        }

        let Some(&u) = units.get(i) else {
            break;
        };
        if u == TAG_OPEN_CHAR_CODE {
            // Reason for fallback: if i + 1 is past the end of units vector, 0 is returned which is not '!' (EXCLAMATION_CHAR_CODE), avoiding false positive special tag match.
            let next_u = units.get(i.saturating_add(1)).copied().unwrap_or(0);
            let is_special_tag = next_u == EXCLAMATION_CHAR_CODE;
            if is_special_tag {
                // Comment: <!-- ... -->
                if units
                    .get(i..i.saturating_add(COMMENT_START.len()))
                    .is_some_and(|s| s == COMMENT_START)
                {
                    let search_from = i.saturating_add(COMMENT_START.len());
                    let Some(end_idx) =
                        find_subsequence(&units, COMMENT_END, search_from)
                    else {
                        bail!("Invalid HTML: {text}");
                    };
                    i = end_idx.saturating_add(COMMENT_END.len());
                    continue;
                }

                // CDATA: <![CDATA[ ... ]]>
                if units
                    .get(i..i.saturating_add(CDATA_START.len()))
                    .is_some_and(|s| s == CDATA_START)
                {
                    let search_from = i.saturating_add(CDATA_START.len());
                    let Some(end_idx) =
                        find_subsequence(&units, CDATA_END, search_from)
                    else {
                        bail!("Invalid HTML: {text}");
                    };
                    i = end_idx.saturating_add(CDATA_END.len());
                    continue;
                }
            }

            {
                let is_end_tag = next_u == FORWARD_SLASH_CHAR_CODE;
                if num_chars == max_len && !is_end_tag {
                    num_chars = num_chars.saturating_add(1);
                    break;
                }

                let mut attribute_quote: u16 = 0;
                let mut end_index = i;
                let mut is_attribute_value = false;

                loop {
                    end_index = end_index.saturating_add(1);
                    if end_index >= units.len() {
                        bail!("Invalid HTML: {text}");
                    }

                    let Some(&cu) = units.get(end_index) else {
                        break;
                    };
                    if is_attribute_value {
                        if attribute_quote != 0 {
                            if cu == attribute_quote {
                                is_attribute_value = false;
                            }
                        } else if is_white_space(cu) {
                            is_attribute_value = false;
                        } else if cu == TAG_CLOSE_CHAR_CODE {
                            is_attribute_value = false;
                            end_index = end_index.saturating_sub(1);
                        }
                    } else if cu == EQUAL_SIGN_CHAR_CODE {
                        while units
                            .get(end_index.saturating_add(1))
                            .copied()
                            .is_some_and(is_white_space)
                        {
                            end_index = end_index.saturating_add(1);
                        }
                        is_attribute_value = true;

                        // Reason for fallback: if end_index + 1 is past end of units, 0 is returned which does not match quote characters.
                        let first_attr = units
                            .get(end_index.saturating_add(1))
                            .copied()
                            .unwrap_or(0);
                        if first_attr == DOUBLE_QUOTE_CHAR_CODE
                            || first_attr == SINGLE_QUOTE_CHAR_CODE
                        {
                            attribute_quote = first_attr;
                            end_index = end_index.saturating_add(1);
                        } else {
                            attribute_quote = 0;
                        }
                    } else if cu == TAG_CLOSE_CHAR_CODE {
                        let tag_name_start =
                            i.saturating_add(if is_end_tag { 2 } else { 1 });
                        let tag_name_end =
                            index_of_white_space(&units, tag_name_start)
                                .min(end_index);
                        // Reason for fallback: malformed HTML tag syntax with invalid range bounds defaults tag name to empty string, causing unparseable tags to be skipped safely
                        let mut tag_name = units
                            .get(tag_name_start..tag_name_end)
                            .map(units_to_string)
                            .unwrap_or_default()
                            .to_ascii_lowercase();
                        if let Some(last) = tag_name.as_bytes().last().copied()
                        {
                            if last == b'/' {
                                tag_name.pop();
                            }
                        }

                        let strip =
                            should_strip(strip_tags.as_ref(), &tag_name);

                        if is_end_tag {
                            let current = tag_stack.pop();
                            if current.as_deref() != Some(tag_name.as_str()) {
                                return Err(anyhow::anyhow!(
                                    "Invalid HTML: {text}"
                                ));
                            }

                            if is_unbreakable_element(&tag_name) {
                                if any_unbreakable_open(&tag_stack) {
                                    // nested unbreakable element
                                } else if strip {
                                    if let Some(start) =
                                        unbreakable_element_index
                                    {
                                        i = start;
                                    }
                                    unbreakable_element_index = None;
                                } else {
                                    unbreakable_element_index = None;
                                    num_chars = num_chars
                                        .saturating_add(image_weight_usize);
                                    if num_chars > max_len {
                                        break;
                                    }
                                }
                            }

                            if is_block_element(&tag_name)
                                && unbreakable_element_index.is_none()
                                && !strip
                            {
                                num_lines = num_lines.saturating_add(1);
                                if num_lines > max_lines {
                                    tag_stack.push(tag_name);
                                    break;
                                }
                            }
                        } else if is_void_element(&tag_name)
                            // Reason for fallback: if end_index is 0, 0 is returned which does not match '/' (FORWARD_SLASH_CHAR_CODE).
                            || units
                                .get(end_index.saturating_sub(1))
                                .copied()
                                .unwrap_or(0)
                                == FORWARD_SLASH_CHAR_CODE
                        {
                            if strip {
                                // stripped elements aren't counted
                            } else if tag_name == "br" {
                                num_lines = num_lines.saturating_add(1);
                                if num_lines > max_lines {
                                    break;
                                }
                            } else if tag_name == "img" {
                                num_chars = num_chars
                                    .saturating_add(image_weight_usize);
                                if num_chars > max_len {
                                    break;
                                }
                            }
                        } else {
                            if any_unbreakable_open(&tag_stack) {
                                // nested
                            } else if is_unbreakable_element(&tag_name) {
                                unbreakable_element_index = Some(i);
                            }
                            tag_stack.push(tag_name.clone());
                        }

                        if strip && unbreakable_element_index.is_none() {
                            units.drain(i..=end_index);
                            i = i.saturating_sub(1);
                        } else {
                            i = end_index;
                        }

                        break;
                    }
                }

                if num_chars > max_len || num_lines > max_lines {
                    break;
                }
            }
        } else if u == AMPERSAND_CHAR_CODE {
            let mut end_index = i.saturating_add(1);
            let mut is_char_ref = true;
            while let Some(&cu) = units.get(end_index) {
                if is_character_reference_character(cu) {
                    end_index = end_index.saturating_add(1);
                } else if cu == SEMICOLON_CHAR_CODE {
                    break;
                } else {
                    is_char_ref = false;
                    break;
                }
            }

            if unbreakable_element_index.is_none() {
                num_chars = num_chars.saturating_add(1);
                if num_chars > max_len {
                    break;
                }
            }

            if is_char_ref
                && end_index < units.len()
                && units.get(end_index) == Some(&SEMICOLON_CHAR_CODE)
            {
                i = end_index;
            }
        } else if u == NEWLINE_CHAR_CODE {
            num_chars = num_chars.saturating_add(1);
            if num_chars > max_len {
                break;
            }
            num_lines = num_lines.saturating_add(1);
            if num_lines > max_lines {
                break;
            }
        } else {
            if unbreakable_element_index.is_none() {
                num_chars = num_chars.saturating_add(1);
                if num_chars > max_len {
                    break;
                }
            }
            if is_high_surrogate(u) {
                if let Some(&next) = units.get(i.saturating_add(1)) {
                    if is_low_surrogate(next) {
                        i = i.saturating_add(1);
                    }
                }
            }
        }

        i = i.saturating_add(1);
    }

    if num_chars > max_len {
        let mut next_char = take_html_char_at(&units, i);

        if !indicator_units.is_empty() {
            let mut peek_index = i.saturating_add(next_char.len());
            while units.get(peek_index) == Some(&TAG_OPEN_CHAR_CODE)
                && units.get(peek_index.saturating_add(1))
                    == Some(&FORWARD_SLASH_CHAR_CODE)
            {
                let Some(tag_end) = units
                    .get(peek_index.saturating_add(2)..)
                    .and_then(|slice| {
                        slice.iter().position(|u| *u == TAG_CLOSE_CHAR_CODE)
                    })
                else {
                    break;
                };
                let next_peek = peek_index
                    .saturating_add(2)
                    .saturating_add(tag_end)
                    .saturating_add(1);
                peek_index = next_peek;
            }

            if peek_index == units.len() || is_line_break(&units, peek_index) {
                i = i.saturating_add(next_char.len());
                // Reason for fallback: when index i reaches or exceeds units length, empty vector indicates end of input stream.
                next_char =
                    units.get(i).copied().map(|u| vec![u]).unwrap_or_default();
            }
        }

        while next_char.first() == Some(&TAG_OPEN_CHAR_CODE)
            && units.get(i.saturating_add(1)) == Some(&FORWARD_SLASH_CHAR_CODE)
        {
            let Some(tag_name) = tag_stack.pop() else {
                break;
            };
            let close_pat = TAG_CLOSE_CHAR_CODE;
            let mut tag_end_index: Option<usize> = None;
            let mut j = i.saturating_add(2);
            while j < units.len() {
                if units.get(j) == Some(&close_pat) {
                    tag_end_index = Some(j);
                    break;
                }
                j = j.saturating_add(1);
            }
            let Some(tag_end_index) = tag_end_index else {
                bail!("Invalid HTML: {text}");
            };

            let Some(between_units) =
                units.get(i.saturating_add(2)..tag_end_index)
            else {
                bail!("Invalid HTML: {text}");
            };
            let between = units_to_string(between_units).trim().to_string();
            if between != tag_name {
                bail!("Invalid HTML: {text}");
            }

            if should_strip(strip_tags.as_ref(), &tag_name) {
                units.drain(i..=tag_end_index);
            } else {
                i = tag_end_index.saturating_add(1);
            }

            // Reason for fallback: when index i reaches or exceeds units length, empty vector indicates end of input stream.
            next_char =
                units.get(i).copied().map(|u| vec![u]).unwrap_or_default();
        }

        if i < units.len() {
            if !break_words {
                let backtrack_start = i.saturating_sub(indicator_units.len());
                let mut j = backtrack_start;
                loop {
                    let Some(&cu) = units.get(j) else {
                        break;
                    };
                    if cu == TAG_CLOSE_CHAR_CODE || cu == SEMICOLON_CHAR_CODE {
                        break;
                    }
                    if cu == NEWLINE_CHAR_CODE || cu == TAG_OPEN_CHAR_CODE {
                        i = j;
                        break;
                    }
                    if is_white_space(cu) {
                        i = j.saturating_add(usize::from(
                            !indicator_units.is_empty(),
                        ));
                        break;
                    }
                    if j == 0 {
                        break;
                    }
                    j = j.saturating_sub(1);
                }
            }

            let insert_indicator = (insert_indicator_at_linebreak
                || !is_line_break(&units, i))
                && has_html_non_whitespace(&units, i);

            while i > 0 {
                if let Some(&prev) = units.get(i.saturating_sub(1)) {
                    if is_white_space(prev) {
                        i = i.saturating_sub(1);
                        continue;
                    }
                }
                break;
            }

            #[expect(
                clippy::expect_used,
                reason = "i <= units.len() invariant in clip_html_text loop"
            )]
            let mut out_units = units
                .get(..i)
                .expect("i <= units.len() is in bounds")
                .to_vec();
            if insert_indicator {
                out_units.extend_from_slice(&indicator_units);
            }

            let out = units_to_string(&out_units);
            return Ok(pop_tag_stack(out, &mut tag_stack, strip_tags.as_ref()));
        }
    } else if num_lines > max_lines {
        let insert_indicator =
            insert_indicator_at_linebreak && has_html_non_whitespace(&units, i);

        while i > 0 {
            if let Some(&prev) = units.get(i.saturating_sub(1)) {
                if is_white_space(prev) {
                    i = i.saturating_sub(1);
                    continue;
                }
            }
            break;
        }

        #[expect(
            clippy::expect_used,
            reason = "i <= units.len() invariant in clip_html_text loop"
        )]
        let mut out_units = units
            .get(..i)
            .expect("i <= units.len() is in bounds")
            .to_vec();
        if insert_indicator {
            out_units.extend_from_slice(&indicator_units);
        }
        let out = units_to_string(&out_units);
        return Ok(pop_tag_stack(out, &mut tag_stack, strip_tags.as_ref()));
    }

    Ok(units_to_string(&units))
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;


    fn get_html_table() -> String {
        r#"<table border="1" cellpadding="1" cellspacing="1" style="width: 500px">
    <tbody>
        <tr>
            <td>fb</td>
            <td>fbfbfb</td>
        </tr>
        <tr>
            <td>google</td>
            <td>twitter</td>
        </tr>
        <tr>
            <td>intel</td>
            <td>amazon</td>
        </tr>
    </tbody>
</table>"#
            .to_string()
    }

    fn get_html_with_svg() -> String {
        "<p>\
        <svg width=\"100%\" height=\"100%\" viewBox=\"0 0 100 100\" \
        xmlns=\"http://www.w3.org/2000/svg\">\n\
        <style>\n\
        /* <![CDATA[ */\n\
        circle {\n\
        fill: orange;\n\
        stroke: black;\n\
        stroke-width: 10px; \
        // Note that the value of a pixel depend on the viewBox\n\
        }\n\
        /* ]]> */\n\
        </style>\n\
        \n\
        <circle cx=\"50\" cy=\"50\" r=\"40\" />\n\
        </svg>test\n\
        </p>"
            .to_string()
    }

    #[crate::ctb_test]
    fn test_examples() {
        let opt: Option<&ClipOptions> = None;
        assert_eq!(clip("foo", 3, opt), "foo");
        assert_eq!(clip("foo", 2, opt), "f…");
        assert_eq!(clip("foo bar", 5, opt), "foo…");
        assert_eq!(clip("foo\nbar", 5, opt), "foo…");
    }

    #[crate::ctb_test]
    fn test_basic_html() {
        let options: Option<&ClipOptions> = None;

        assert_eq!(clip("<p>Lorum ipsum</p>", 5, options), "<p>Loru…</p>");
        assert_eq!(
            clip("<p><i>Lorum</i> <i>ipsum</i></p>", 5, options),
            "<p><i>Loru…</i></p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i> <i>ipsum</i></p>", 6, options),
            "<p><i>Lorum</i>…</p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i> <i>ipsum</i></p>", 7, options),
            "<p><i>Lorum</i>…</p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i>\n<i>ipsum</i></p>", 5, options),
            "<p><i>Lorum</i>…</p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i><br><i>ipsum</i></p>", 5, options),
            "<p><i>Lorum</i>…</p>"
        );

        assert_eq!(
            clip("<p><i>Lorum</i></p>", 5, options),
            "<p><i>Lorum</i></p>"
        );

        assert_eq!(
            clip("<p><i>Lorum</i>a</p>", 5, options),
            "<p><i>Loru…</i></p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p>a", 5, options),
            "<p><i>Loru…</i></p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i>a</p>", 6, options),
            "<p><i>Lorum</i>a</p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p>a", 6, options),
            "<p><i>Lorum</i></p>a"
        );
        assert_eq!(
            clip("<p><i>Lorum</i>aA</p>", 6, options),
            "<p><i>Lorum</i>…</p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p>aA", 6, options),
            "<p><i>Lorum</i></p>…"
        );
        assert_eq!(
            clip("<p><i>Lorum</i>a</p>", 7, options),
            "<p><i>Lorum</i>a</p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p>a", 7, options),
            "<p><i>Lorum</i></p>a"
        );
        assert_eq!(
            clip("<p><i>Lorum</i>aA</p>", 7, options),
            "<p><i>Lorum</i>aA</p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p>aA", 7, options),
            "<p><i>Lorum</i></p>aA"
        );

        assert_eq!(
            clip("<p><i>Lorum</i> </p>", 5, options),
            "<p><i>Loru…</i></p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p> ", 5, options),
            "<p><i>Loru…</i></p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i> </p>", 6, options),
            "<p><i>Lorum</i> </p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p> ", 6, options),
            "<p><i>Lorum</i></p> "
        );
        assert_eq!(
            clip("<p><i>Lorum</i>  </p>", 6, options),
            "<p><i>Lorum</i></p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p>  ", 6, options),
            "<p><i>Lorum</i></p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i> </p>", 7, options),
            "<p><i>Lorum</i> </p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p> ", 7, options),
            "<p><i>Lorum</i></p> "
        );
        assert_eq!(
            clip("<p><i>Lorum</i>  </p>", 7, options),
            "<p><i>Lorum</i>  </p>"
        );
        assert_eq!(
            clip("<p><i>Lorum</i></p>  ", 7, options),
            "<p><i>Lorum</i></p>  "
        );

        assert_eq!(clip("Lo<ins>rum</ins>", 4, options), "Lo<ins>r…</ins>");
        assert_eq!(clip("Lo<del>rum</del>", 4, options), "Lo<del>r…</del>");

        assert_eq!(
            clip(
                "<a href=\"http://just-a-link.com\">Just a link</a>",
                8,
                options
            ),
            "<a href=\"http://just-a-link.com\">Just a…</a>"
        );

        assert_eq!(
            clip(
                "<a href=\"http://just-a-link.com\">Just a link</a>, yo",
                13,
                options
            ),
            "<a href=\"http://just-a-link.com\">Just a link</a>,…"
        );
    }

    #[crate::ctb_test]
    fn test_html_comments() {
        let options: Option<&ClipOptions> = None;

        assert_eq!(
            clip("<b><!-- this is bold -->bold</b>", 4, options),
            "<b><!-- this is bold -->bold</b>"
        );

        assert_eq!(
            clip("<b><!-- this is bold -->bold</b>", 3, options),
            "<b><!-- this is bold -->bo…</b>"
        );
    }

    #[crate::ctb_test]
    fn test_special_characters_in_attribute_values() {
        let options: Option<&ClipOptions> = None;

        assert_eq!(
            clip("<b class=\"<i>\">bold</b>", 4, options),
            "<b class=\"<i>\">bold</b>"
        );
        assert_eq!(
            clip("<b class=\"<i>\">bold</b>", 3, options),
            "<b class=\"<i>\">bo…</b>"
        );
        assert_eq!(
            clip("<b class=\"'test'\">bold</b>", 4, options),
            "<b class=\"'test'\">bold</b>"
        );
        assert_eq!(
            clip("<b class=\"'test'\">bold</b>", 3, options),
            "<b class=\"'test'\">bo…</b>"
        );

        assert_eq!(
            clip("<b class='javascript:alert(\"hoi\");'>bold</b>", 4, options),
            "<b class='javascript:alert(\"hoi\");'>bold</b>"
        );

        assert_eq!(
            clip("<b class='javascript:alert(\"hoi\");'>bold</b>", 3, options),
            "<b class='javascript:alert(\"hoi\");'>bo…</b>"
        );
    }

    #[crate::ctb_test]
    fn test_embedded_svg() {
        let options = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                html: Some(true),
                ..Default::default()
            },
            image_weight: Some(5),
            ..Default::default()
        }));

        let input = get_html_with_svg();

        // This is mostly the same but lacks the newline before </p>".
        let expected = "<p>\
        <svg width=\"100%\" height=\"100%\" viewBox=\"0 0 100 100\" \
        xmlns=\"http://www.w3.org/2000/svg\">\n\
        <style>\n\
        /* <![CDATA[ */\n\
        circle {\n\
        fill: orange;\n\
        stroke: black;\n\
        stroke-width: 10px; \
        // Note that the value of a pixel depend on the viewBox\n\
        }\n\
        /* ]]> */\n\
        </style>\n\
        \n\
        <circle cx=\"50\" cy=\"50\" r=\"40\" />\n\
        </svg>test\
        </p>"
            .to_string();

        // Note: this test is now valid Rust syntax; behavior will be addressed
        // once `clip` is implemented.
        assert_eq!(clip(&input.clone(), 9, options), expected);
    }


    #[crate::ctb_test]
    fn test_odd_html() {
        let options: Option<&ClipOptions> = None;

        assert_eq!(clip("<p>foo > bar</p>", 9, options), "<p>foo > bar</p>");
        assert_eq!(
            clip("<p><i>Lorum>>></i> <i>ipsum</i></p>", 7, options),
            "<p><i>Lorum>…</i></p>"
        );
    }

    #[crate::ctb_test]
    fn test_ampersand() {
        let options: Option<&ClipOptions> = None;

        assert_eq!(clip("&", 1, options), "&");
        assert_eq!(clip("&", 2, options), "&");
        assert_eq!(clip("&lt;", 1, options), "&lt;");
        assert_eq!(clip("&lt;", 2, options), "&lt;");
        assert_eq!(clip("&amp;", 1, options), "&amp;");
        assert_eq!(clip("&amp;", 2, options), "&amp;");
        assert_eq!(clip("<p>&</p>", 1, options), "…");
        assert_eq!(clip("<p>&</p>", 2, options), "<p>&</p>");
        assert_eq!(clip("<p>&lt;</p>", 1, options), "…");
        assert_eq!(clip("<p>&lt;</p>", 2, options), "<p>&lt;</p>");
        assert_eq!(clip("<p>&amp;</p>", 1, options), "…");
        assert_eq!(clip("<p>&amp;</p>", 2, options), "<p>&amp;</p>");

        assert_eq!(clip("foo & bar", 5, options), "foo…");
        assert_eq!(clip("foo & bar", 9, options), "foo & bar");
        assert_eq!(clip("foo&<i>bar</i>", 5, options), "foo&…");
        assert_eq!(clip("foo&<i>bar</i>", 7, options), "foo&<i>bar</i>");
        assert_eq!(clip("foo&&& bar", 5, options), "foo&…");
        assert_eq!(clip("foo&&& bar", 10, options), "foo&&& bar");

        assert_eq!(
            clip(
                "<a href=\"http://example.com/?x=1&y=2\">foo</a>",
                3,
                options
            ),
            "<a href=\"http://example.com/?x=1&y=2\">foo</a>"
        );
        assert_eq!(clip("&123", 4, options), "&123");
        assert_eq!(clip("&abc", 4, options), "&abc");
        assert_eq!(clip("foo &0 bar", 10, options), "foo &0 bar");
        assert_eq!(clip("foo &lolwat bar", 15, options), "foo &lolwat bar");
    }

    #[crate::ctb_test]
    fn test_ampersand_without_indicator() {
        let options = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                html: Some(true),
                indicator: Some(String::new()),
                ..Default::default()
            },
            ..Default::default()
        }));

        assert_eq!(clip("&", 1, options), "&");
        assert_eq!(clip("&", 2, options), "&");
        assert_eq!(clip("&lt;", 1, options), "&lt;");
        assert_eq!(clip("&lt;", 2, options), "&lt;");
        assert_eq!(clip("&amp;", 1, options), "&amp;");
        assert_eq!(clip("&amp;", 2, options), "&amp;");
        assert_eq!(clip("<p>&</p>", 1, options), "<p>&</p>");
        assert_eq!(clip("<p>&</p>", 2, options), "<p>&</p>");
        assert_eq!(clip("<p>&lt;</p>", 1, options), "<p>&lt;</p>");
        assert_eq!(clip("<p>&lt;</p>", 2, options), "<p>&lt;</p>");
        assert_eq!(clip("<p>&amp;</p>", 1, options), "<p>&amp;</p>");
        assert_eq!(clip("<p>&amp;</p>", 2, options), "<p>&amp;</p>");

        assert_eq!(clip("foo & bar", 5, options), "foo &");
        assert_eq!(clip("foo & bar", 9, options), "foo & bar");
        // Ideally "bar" wouldn't have been broken, but we accept this
        // limitation when encountering tags during backtracking:
        assert_eq!(clip("foo&<i>bar</i>", 5, options), "foo&<i>b</i>");
        assert_eq!(clip("foo&<i>bar</i>", 7, options), "foo&<i>bar</i>");
        assert_eq!(clip("foo&&& bar", 5, options), "foo&&");
        assert_eq!(clip("foo&&& bar", 10, options), "foo&&& bar");

        assert_eq!(
            clip(
                "<a href=\"http://example.com/?x=1&y=2\">foo</a>",
                3,
                options
            ),
            "<a href=\"http://example.com/?x=1&y=2\">foo</a>"
        );
        assert_eq!(clip("&123", 4, options), "&123");
        assert_eq!(clip("&abc", 4, options), "&abc");
        assert_eq!(clip("foo &0 bar", 10, options), "foo &0 bar");
        assert_eq!(clip("foo &lolwat bar", 15, options), "foo &lolwat bar");
    }

    #[crate::ctb_test]
    fn test_ampersand_without_indicator_and_break_words() {
        let options = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                break_words: Some(true),
                html: Some(true),
                indicator: Some(String::new()),
                ..Default::default()
            },
            ..Default::default()
        }));

        assert_eq!(clip("&", 1, options), "&");
        assert_eq!(clip("&", 2, options), "&");
        assert_eq!(clip("&lt;", 1, options), "&lt;");
        assert_eq!(clip("&lt;", 2, options), "&lt;");
        assert_eq!(clip("&amp;", 1, options), "&amp;");
        assert_eq!(clip("&amp;", 2, options), "&amp;");
        assert_eq!(clip("<p>&</p>", 1, options), "<p>&</p>");
        assert_eq!(clip("<p>&</p>", 2, options), "<p>&</p>");
        assert_eq!(clip("<p>&lt;</p>", 1, options), "<p>&lt;</p>");
        assert_eq!(clip("<p>&lt;</p>", 2, options), "<p>&lt;</p>");
        assert_eq!(clip("<p>&amp;</p>", 1, options), "<p>&amp;</p>");
        assert_eq!(clip("<p>&amp;</p>", 2, options), "<p>&amp;</p>");

        assert_eq!(clip("foo & bar", 5, options), "foo &");
        assert_eq!(clip("foo & bar", 9, options), "foo & bar");
        assert_eq!(clip("foo&<i>bar</i>", 5, options), "foo&<i>b</i>");
        assert_eq!(clip("foo&<i>bar</i>", 7, options), "foo&<i>bar</i>");
        assert_eq!(clip("foo&&& bar", 5, options), "foo&&");
        assert_eq!(clip("foo&&& bar", 10, options), "foo&&& bar");

        assert_eq!(
            clip(
                "<a href=\"http://example.com/?x=1&y=2\">foo</a>",
                3,
                options
            ),
            "<a href=\"http://example.com/?x=1&y=2\">foo</a>"
        );
        assert_eq!(clip("&123", 4, options), "&123");
        assert_eq!(clip("&abc", 4, options), "&abc");
        assert_eq!(clip("foo &0 bar", 10, options), "foo &0 bar");
        assert_eq!(clip("foo &lolwat bar", 15, options), "foo &lolwat bar");
    }

    #[crate::ctb_test]
    fn test_edge_cases() {
        let options = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                break_words: Some(true),
                html: Some(true),
                indicator: Some("...".to_string()),
                ..Default::default()
            },
            ..Default::default()
        }));

        assert_eq!(
            clip(
                "one <a href=\"#\">two - three <br>four</a> five",
                0,
                options
            ),
            "..."
        );
        assert_eq!(
            clip(
                "<p>one <a href=\"#\">two - three <br>four</a> five</p>",
                0,
                options
            ),
            "..."
        );
        assert_eq!(
            clip(
                "<p>one <a href=\"#\">two - three <br>four</a> five</p>",
                6,
                options
            ),
            "<p>one...</p>"
        );
    }

    #[crate::ctb_test]
    fn test_upstream_issue_12_split_tables() {
        let html = get_html_table();

        let options_26 = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                html: Some(true),
                break_words: Some(true),
                ..Default::default()
            },
            ..Default::default()
        }));
        let options_25 = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                html: Some(true),
                break_words: Some(true),
                ..Default::default()
            },
            ..Default::default()
        }));
        let options_25_2 = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                html: Some(true),
                break_words: Some(true),
                max_lines: Some(2),
                ..Default::default()
            },
            ..Default::default()
        }));

        assert_eq!(
            clip(&html.clone(), 26, options_26),
            r#"<table border="1" cellpadding="1" cellspacing="1" style="width: 500px">
    <tbody>
        <tr>
            <td>fb</td>
            <td>fbfbfb</td>
        </tr>
        <tr>
            <td>google</td>
            <td>twitter</td>
        </tr>
        <tr>
            <td>intel</td>…</tr></tbody></table>"#
                .to_string()
        );

        assert_eq!(
            clip(&html.clone(), 25, options_25),
            r#"<table border="1" cellpadding="1" cellspacing="1" style="width: 500px">
    <tbody>
        <tr>
            <td>fb</td>
            <td>fbfbfb</td>
        </tr>
        <tr>
            <td>google</td>
            <td>twitter</td>
        </tr>
        <tr>
            <td>int…</td></tr></tbody></table>"#
                .to_string()
        );

        assert_eq!(
            clip(&html, 25, options_25_2),
            r#"<table border="1" cellpadding="1" cellspacing="1" style="width: 500px">
    <tbody>
        <tr>
            <td>fb</td>
            <td>fbfbfb</td>
        </tr>
        <tr>
            <td>google</td>
            <td>twitter</td>…</tr></tbody></table>"#
                .to_string()
        );
    }

    #[crate::ctb_test]
    fn test_strip_tags() {
        // Basic stripping of tags:
        let html_with_image =
            "<p>Image <img alt=\"blup\" src=\"#\"> and such</p>";

        let options_strip_none = Some(&html_options(ClipHtmlOptions {
            strip_tags: Some(StripTags::Tags(Vec::new())),
            ..Default::default()
        }));
        let options_default: Option<&ClipOptions> = None;
        assert_eq!(
            clip(html_with_image, 12, options_strip_none),
            clip(html_with_image, 12, options_default)
        );

        let options_strip_img = Some(&html_options(ClipHtmlOptions {
            strip_tags: Some(StripTags::Tags(vec!["img".to_string()])),
            ..Default::default()
        }));
        assert_eq!(
            clip(html_with_image, 12, options_strip_img),
            "<p>Image  and…</p>"
        );

        let options_strip_img_p = Some(&html_options(ClipHtmlOptions {
            strip_tags: Some(StripTags::Tags(vec![
                "img".to_string(),
                "p".to_string(),
            ])),
            ..Default::default()
        }));
        assert_eq!(
            clip(html_with_image, 12, options_strip_img_p),
            "Image  and…"
        );

        let options_strip_all = Some(&html_options(ClipHtmlOptions {
            strip_tags: Some(StripTags::All(true)),
            ..Default::default()
        }));
        assert_eq!(clip(html_with_image, 12, options_strip_all), "Image  and…");

        assert_eq!(
            clip(html_with_image, 15, options_strip_img),
            "<p>Image  and such</p>"
        );

        // Links are stripped (but content is preserved):
        let html_with_link = "<a href=\"http://example.com/?x=1&y=2\">foo</a>";
        let options_strip_a = Some(&html_options(ClipHtmlOptions {
            strip_tags: Some(StripTags::Tags(vec!["a".to_string()])),
            ..Default::default()
        }));
        assert_eq!(clip(html_with_link, 3, options_strip_a), "foo");

        let options_strip_b = Some(&html_options(ClipHtmlOptions {
            strip_tags: Some(StripTags::Tags(vec!["b".to_string()])),
            ..Default::default()
        }));
        assert_eq!(clip(html_with_link, 3, options_strip_b), html_with_link);

        // Same for tables, but whitespace is also simplified:
        let html_with_table = r#"hello <table border="1" cellpadding="1" cellspacing="1" style="width: 500px">
    <tbody>
        <tr>
            <td>fb</td>
            <td>fbfbfb</td>
        </tr>
        <tr>
            <td>google</td>
            <td>twitter</td>
        </tr>
        <tr>
            <td>intel</td>
            <td>amazon</td>
        </tr>
    </tbody>
</table> world"#;

        assert_eq!(clip(html_with_table, 10, options_strip_all), "hello fb…");
        assert_eq!(
            clip(html_with_table, 16, options_strip_all),
            "hello fb fbfbfb…"
        );
        assert_eq!(
            clip(html_with_table, 24, options_strip_all),
            "hello fb fbfbfb google…"
        );

        // SVG's `imageWeight` should not be counted when stripped:
        let html_with_svg = get_html_with_svg();
        let options_strip_svg = Some(&html_options(ClipHtmlOptions {
            strip_tags: Some(StripTags::Tags(vec!["svg".to_string()])),
            ..Default::default()
        }));
        assert_eq!(
            clip(&html_with_svg.clone(), 3, options_strip_svg),
            "<p>te…</p>"
        );
        assert_eq!(clip(&html_with_svg, 4, options_strip_svg), "<p>test</p>");
    }

    #[crate::ctb_test]
    fn test_disable_indicator_at_line_break() {
        let base = ClipHtmlOptions {
            common: CommonClipOptions {
                html: Some(true),
                insert_indicator_at_linebreak: Some(false),
                ..Default::default()
            },
            ..Default::default()
        };

        let options = Some(&html_options(base.clone()));
        assert_eq!(clip("Lorum\nipsum", 10, options), "Lorum");

        let options_max_lines_1 = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                max_lines: Some(1),
                ..base.common.clone()
            },
            ..base.clone()
        }));
        assert_eq!(clip("Lorum\nipsum", 100, options_max_lines_1), "Lorum");

        assert_eq!(clip("Lorum<br/>ipsum", 100, options_max_lines_1), "Lorum");

        let options_max_lines_2 = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                max_lines: Some(2),
                ..base.common.clone()
            },
            ..base.clone()
        }));
        assert_eq!(clip("Lorum\n\nipsum", 100, options_max_lines_2), "Lorum");

        assert_eq!(clip("<p>&</p>", 1, options), "");
        assert_eq!(clip("<p>&lt;</p>", 1, options), "");

        assert_eq!(
            clip(
                "<p>Lorem ipsum</p><p>Lorem ipsum</p>",
                100,
                options_max_lines_1
            ),
            "<p>Lorem ipsum</p>"
        );

        let options_indicator_ellipsis = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                indicator: Some("...".to_string()),
                ..base.common.clone()
            },
            ..base.clone()
        }));
        assert_eq!(
            clip(
                "<p>one <a href=\"#\">two - three <br>four</a> five</p>",
                0,
                options_indicator_ellipsis
            ),
            ""
        );

        let options_break_words = Some(&html_options(ClipHtmlOptions {
            common: CommonClipOptions {
                break_words: Some(true),
                ..base.common.clone()
            },
            ..base.clone()
        }));
        assert_eq!(
            clip(&get_html_table(), 26, options_break_words),
            r#"<table border="1" cellpadding="1" cellspacing="1" style="width: 500px">
    <tbody>
        <tr>
            <td>fb</td>
            <td>fbfbfb</td>
        </tr>
        <tr>
            <td>google</td>
            <td>twitter</td>
        </tr>
        <tr>
            <td>intel</td></tr></tbody></table>"#
                .to_string()
        );

        let options_strip_tags_svg = Some(&html_options(ClipHtmlOptions {
            common: base.common.clone(),
            strip_tags: Some(StripTags::Tags(vec!["svg".to_string()])),
            ..base
        }));
        assert_eq!(
            clip(&get_html_with_svg(), 4, options_strip_tags_svg),
            "<p>test</p>"
        );
    }
}

/*

// This file is a port of text-clipper (https://github.com/arendjr/text-clipper):

The MIT License (MIT)

Copyright (c) 2016-2024 Arend van Beelen jr., Speakap B.V.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.



*/
