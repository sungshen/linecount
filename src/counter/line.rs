use std::fs;

pub(crate) fn Line(content : &str) -> usize {
    content.lines().count()
}
