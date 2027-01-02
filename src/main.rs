mod minesweeper;

/// 盤面の縦横の大きさ
const SIZE: usize = 9;

/// 地雷の数
const MINES: usize = 10;

fn main() {
    let map = minesweeper::init_map(SIZE, MINES);

    // 盤面表示
    for row in map {
        for cell in row {
            print!("{:}", cell);
        }
        print!("\n");
    }
}
