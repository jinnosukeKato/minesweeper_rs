fn main() {
    let map: [[bool; 9]; 9] = [[false; 9]; 9]; // 盤面を表す 添字は行，列の順

    for row in map {
        for cell in row {
            print!("{}", if cell { "1" } else { "0" });
        }
        print!("\n");
    }
    println!("Hello, world!");
}
