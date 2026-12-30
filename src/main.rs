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

fn main() {
    // 盤面を表す 添字は行，列の順
    let map: [[Cell; 9]; 9] = [[Cell {
        content: CellContent::Empty,
        view: CellView::Hidden,
    }; 9]; 9];

    for row in map {
        for cell in row {
            print!(
                "{}",
                if cell.view == CellView::Hidden {
                    "o"
                } else {
                    "why u can see this?"
                }
            );
        }
        print!("\n");
    }
}
