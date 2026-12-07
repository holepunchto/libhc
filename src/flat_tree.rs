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

// Returns the roots of the full tree spanning the nodes before `i`, which must
// be a leaf index.
pub fn full_roots(i: u64) -> Vec<u64> {
    let mut roots = Vec::new();
    let mut remaining = i / 2;
    let mut offset = 0;

    while remaining > 0 {
        let factor = 1 << remaining.ilog2();
        roots.push(offset + factor - 1);
        offset += 2 * factor;
        remaining -= factor;
    }

    roots
}
