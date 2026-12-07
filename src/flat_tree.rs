fn depth(index: u64) -> u32 {
    index.trailing_ones()
}

fn offset(index: u64) -> u64 {
    index >> (depth(index) + 1)
}

fn index(depth: u32, offset: u64) -> u64 {
    (offset << (depth + 1)) | ((1 << depth) - 1)
}

pub fn sibling(i: u64) -> u64 {
    index(depth(i), offset(i) ^ 1)
}

pub fn parent(i: u64) -> u64 {
    index(depth(i) + 1, offset(i) >> 1)
}
