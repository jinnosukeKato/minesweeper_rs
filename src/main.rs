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

/// 与えられたサイズでマップを初期化して返す
/// N*Nのマップにmines個の地雷を仕込む
fn init_map(n: usize, mines: usize) -> Vec<Vec<Cell>> {
    // 盤面を表す 添字は行，列の順
    let mut map = vec![
        vec![
            Cell {
                content: CellContent::Empty,
                view: CellView::Hidden,
            };
            n
        ];
        n
    ];

    // 地雷をmine個仕込む
    // 0からn*nまでの間でmines点をサンプルしてイテレーション
    for i in rand::seq::index::sample(&mut rand::rng(), n * n, mines) {
        map[i / n][i % n].content = CellContent::Mine;
    }

    // 地雷の近傍1マス，計8マスに数値を設定する
    for y in 0..n {
        for x in 0..n {
            if map[y][x].content != CellContent::Mine {
                continue;
            }

            for ny in y.saturating_sub(1)..=(y + 1).min(n - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(n - 1) {
                    let content = &mut map[ny][nx].content;
                    *content = match *content {
                        CellContent::Mine => CellContent::Mine,
                        CellContent::Empty => CellContent::Adjacent(1),
                        CellContent::Adjacent(k) => CellContent::Adjacent(k + 1),
                    };
                }
            }
        }
    }

    return map;
}

fn main() {
    let map = init_map(SIZE, MINES);

    // 盤面表示
    for row in map {
        for cell in row {
            print!("{:?}", cell);
        }
        print!("\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地雷の数が設定通りになっているか検証する
    #[test]
    fn assert_num_of_mines() {
        let n = 10;
        let mines = 2;

        let map = init_map(n, mines);
        assert_eq!(
            map.iter()
                .flatten()
                .filter(|c| c.content == CellContent::Mine)
                .count(),
            mines
        );
    }
}
