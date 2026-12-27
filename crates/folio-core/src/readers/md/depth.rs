//! A bound on how deep comrak's tree nests: the translation and everything
//! that walks the model afterwards recurse once per level, and a few kilobytes
//! of markers would overflow the stack.

use comrak::nodes::{AstNode, NodeValue};

/// Real documents stay in single digits; the reader alone overflows a 2 MB
/// thread of a debug build past 700.
pub const MAX_DEPTH: usize = 64;

/// Unwraps what nests past [`MAX_DEPTH`]: the markup is gone and its content
/// stays. Without recursion, for the tree is as deep as the file wants.
pub fn cap_depth<'a>(root: &'a AstNode<'a>) {
    let mut pending = vec![(root, 0)];
    while let Some((node, above)) = pending.pop() {
        let depth = above + usize::from(is_level(node));
        pending.extend(node.children().map(|child| (child, depth)));
        if depth > MAX_DEPTH && is_wrapper(node) {
            unwrap(node);
        }
    }
}

/// What puts its content one level deeper in the model, or in the translation.
fn is_level<'a>(node: &'a AstNode<'a>) -> bool {
    matches!(
        node.data().value,
        NodeValue::BlockQuote
            | NodeValue::List(_)
            | NodeValue::Strong(_)
            | NodeValue::Emph(_)
            | NodeValue::Link(_)
            | NodeValue::Image(_)
            | NodeValue::Strikethrough(_)
    )
}

/// The items of a list go with it.
fn is_wrapper<'a>(node: &'a AstNode<'a>) -> bool {
    let item = matches!(
        node.data().value,
        NodeValue::Item(_) | NodeValue::TaskItem(_)
    );
    item || is_level(node)
}

fn unwrap<'a>(node: &'a AstNode<'a>) {
    let children: Vec<_> = node.children().collect();
    for child in children {
        node.insert_before(child);
    }
    node.detach();
}
