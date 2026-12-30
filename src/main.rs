use core::fmt;

/// セルの内部状態
#[derive(Copy, Clone, PartialEq)]
enum CellContent {
    /// 地雷
    Mine,
    /// 空
    Empty,
    /// 数字マス
    Adjacent(u8),
}

/// セルの表示状態
#[derive(Copy, Clone, PartialEq)]
enum CellView {
    Hidden,
    Flagged,
    Revealed,
}

/// セルの表示と内部の状態の組
#[derive(Copy, Clone, PartialEq)]
struct Cell {
    content: CellContent,
    view: CellView,
}

impl fmt::Debug for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use CellContent::*;
        use CellView::*;

        match &self.view {
            &Hidden => write!(f, " "),
            &Flagged => write!(f, "P"),
            &Revealed => match &self.content {
                &Mine => write!(f, "B"),
                &Empty => write!(f, " "),
                &Adjacent(n) => write!(f, "{}", n),
            },
        }
    }
}

/// 盤面の縦横の大きさ
const SIZE: usize = 9;

/// 地雷の数
const MINES: usize = 10;

fn init_map() -> [[Cell; SIZE]; SIZE] {
    // 盤面を表す 添字は行，列の順
    let mut map: [[Cell; SIZE]; SIZE] = [[Cell {
        content: CellContent::Empty,
        view: CellView::Hidden,
    }; SIZE]; SIZE];

    // 0からSIZE*SIZEまでの間でMINES点をサンプルしてイテレーション
    for n in rand::seq::index::sample(&mut rand::rng(), SIZE * SIZE, MINES) {
        map[n / SIZE][n % SIZE].content = CellContent::Mine;
    }

    return map;
}

fn main() {
    let map = init_map();

    // 盤面表示
    for row in map {
        for cell in row {
            print!("{:?}", cell);
        }
        print!("\n");
    }
}
