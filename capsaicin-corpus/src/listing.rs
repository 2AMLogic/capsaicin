//! Device and node counts from the oracle's expanded listing (`listing e`):
//! subcircuits flattened, one line per card, model cards inline.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counts {
    /// Element cards in the listing: everything that is not a `.` directive.
    pub devices: usize,
    /// Distinct non-ground nodes named by those elements.
    pub nodes: usize,
    /// The nodes in order of first appearance.
    pub nodes_list: Vec<String>,
}

/// Element letters whose last non-parameter token is a model name rather than
/// a node: `d`, `q`, `m`, `j`, `z`, `b`, `s`, and `x` with its subcircuit name.
const MODEL_LAST: &[char] = &['d', 'q', 'm', 'j', 'z', 'b', 's', 'x'];

/// Fixed node counts where the arity never varies.
fn fixed_nodes(letter: char) -> Option<usize> {
    match letter {
        'r' | 'c' | 'l' | 'v' | 'i' | 'f' | 'h' | 'w' => Some(2),
        't' | 'o' | 'y' => Some(4),
        'k' => Some(0),
        _ => None,
    }
}

/// Tokens that begin a behavioural source expression rather than a node.
const CONTROL_WORDS: &[&str] = &["value", "vol", "cur", "table", "poly", "limit", "expr"];

fn is_param(token: &str) -> bool {
    token.contains('=')
        || token.contains('{')
        || token.contains('(')
        || token
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || c == '-' || c == '+' || c == '.')
        || CONTROL_WORDS.contains(&token.to_ascii_lowercase().as_str())
}

pub fn parse_expanded_listing(text: &str) -> Counts {
    let mut cards: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix('+') {
            if let Some(last) = cards.last_mut() {
                last.push(' ');
                last.push_str(rest);
            }
            continue;
        }
        if let Some((index, card)) = trimmed
            .find(':')
            .filter(|&i| trimmed[..i].trim_end().chars().all(|c| c.is_ascii_digit()))
            .map(|i| (i, trimmed[i + 1..].trim_start()))
        {
            if index > 0 && !card.is_empty() {
                cards.push(card.to_string());
            }
        }
    }
    let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
    let models: BTreeSet<&str> = cards
        .iter()
        .filter_map(|c| c.strip_prefix(".model "))
        .filter_map(|rest| rest.split_whitespace().next())
        .collect();

    let mut devices = 0;
    let mut nodes = Vec::new();
    for card in &cards {
        if card.starts_with('.') {
            continue;
        }
        devices += 1;
        let mut tokens = card.split_whitespace();
        let name = tokens.next().unwrap_or("");
        let letter = name.chars().next().unwrap_or(' ').to_ascii_lowercase();
        let rest: Vec<&str> = tokens.collect();
        let node_tokens: Vec<&str> = if let Some(n) = fixed_nodes(letter) {
            rest.into_iter().take(n).collect()
        } else if MODEL_LAST.contains(&letter) {
            let plain: Vec<&str> = rest.into_iter().filter(|t| !is_param(t)).collect();
            match plain.split_last() {
                Some((_, head)) => head.to_vec(),
                None => Vec::new(),
            }
        } else {
            let mut taken = Vec::new();
            for t in &rest {
                if taken.len() == 4 || is_param(t) || models.contains(t) {
                    break;
                }
                taken.push(*t);
            }
            taken
        };
        for t in node_tokens {
            if t != "0" && !nodes.iter().any(|n| n == t) {
                nodes.push(t.to_string());
            }
        }
    }
    Counts {
        devices,
        nodes: nodes.len(),
        nodes_list: nodes,
    }
}
