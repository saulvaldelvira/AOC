
fn find_code(barcode: &str) -> usize {
    'main: for chunk_width in 1..barcode.len() {
        let mut table = Vec::<u8>::with_capacity(chunk_width);
        table.resize(chunk_width, b'?');

        for c in barcode.as_bytes().chunks(chunk_width) {
            for (col, val) in c.iter().enumerate() {
                if table[col] == b'?' {
                    table[col] = *val;
                } else if *val != b'?' && table[col] != *val {
                    continue 'main;
                }
            }
        }
        return chunk_width;
    }

    barcode.len()
}

fn solve(program: &[impl AsRef<str>]) -> (usize, usize) {
    let mut pt1 = 0;
    let mut pt2_input = String::new();

    for line in program.iter().map(AsRef::as_ref) {
        pt1 += find_code(line);
        pt2_input.push_str(line);
    }

    (pt1, find_code(&pt2_input))
}

fn main() {
    let input: Vec<_> = aoc::get_input_file_lines().collect();
    aoc::run(|| solve(&input));
}

#[cfg(test)]
mod test {
    use crate::find_code;

    #[test]
    fn test() {
        let inputs = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            ("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", 16),
        ];

        for (src, len) in inputs {
            assert_eq!(find_code(src), len);
        }
    }
}
