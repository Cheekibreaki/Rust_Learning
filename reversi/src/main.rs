use std::io::{self, Write};

const EMPTY: u8 = 0;
const BLACK: u8 = 1;
const WHITE: u8 = 2;
const INVALID_MSG: &str = "Invalid move. Try again.";

type Board = [[u8; 8]; 8];

const DIRS: [(i32, i32); 8] = [
    (-1, -1), 
    (-1, 0), 
    (-1, 1),
    (0, -1), 
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

fn opponent(p: u8) -> u8 {
    if p == BLACK {
        return WHITE;
    } else {
        return BLACK;
    }
}

fn in_bounds(r: i32, c: i32) -> bool {
    if r >= 0 && r < 8 && c >= 0 && c < 8 {
        return true;
    }
    return false;
}

fn init_board(board: &mut Board) {
    for r in 0..8 { 
        for c in 0..8 { 
            board[r][c] = EMPTY;
        } 
    }
    board[3][3] = WHITE; 
    board[3][4] = BLACK;
    board[4][3] = BLACK; 
    board[4][4] = WHITE;
}

fn flips_in_dir(board: &Board, player: u8, r0: usize, c0: usize, dir: (i32, i32)) -> u32 {
    let (dr, dc) = dir;
    let mut r = r0 as i32 + dr;
    let mut c = c0 as i32 + dc;
    let opp = opponent(player);

    
    if !in_bounds(r, c) {
        return 0;
    }
    if board[r as usize][c as usize] != opp {
        return 0;
    }

    
    let mut count: u32 = 0;
    while in_bounds(r, c) && board[r as usize][c as usize] == opp {
        count += 1;
        r += dr;
        c += dc;
    }

    
    if !in_bounds(r, c) {
        return 0;
    }
    if board[r as usize][c as usize] != player {
        return 0;
    }

    return count
}

fn would_flip(board: &Board, player: u8, r: usize, c: usize) -> u32 {
    if board[r][c] != EMPTY {
        return 0;
    }
    let mut total = 0u32;
    for d in DIRS { 
        total += flips_in_dir(board, player, r, c, d);
    }
    total
}

fn apply_move(board: &mut Board, player: u8, r: usize, c: usize) -> u32 {
    let flips = would_flip(board, player, r, c);
    if flips == 0 {
        return 0;
    }

    board[r][c] = player;

    
    for d in DIRS {
        let k = flips_in_dir(board, player, r, c, d);
        if k == 0 {
            continue;
        }

        let (dr, dc) = d;
        let mut rr = r as i32 + dr;
        let mut cc = c as i32 + dc;

        
        let mut i = 0;
        while i < k {
            board[rr as usize][cc as usize] = player;
            rr += dr;
            cc += dc;
            i += 1;
        }
    }

    return flips
}

fn has_any_move(board: &Board, player: u8) -> bool {
    for row in 0..8 {
        for col in 0..8 {
            if would_flip(board, player, row, col) > 0 { 
                return true;
            }
        }
    }
    false
}

fn count_discs(board: &Board, user: u8) -> u32 {
    let mut s = 0u32;
    for r in 0..8 { 
        for c in 0..8 { 
            if board[r][c] == user 
            { s += 1; } 
        } 
    }
    return s
}

fn print_board(board: &Board) {
    const ROWS: [char; 8] = ['a','b','c','d','e','f','g','h'];
    print!("  ");
    print!("abcdefgh");
    println!();

    for r in 0..8 {
        print!("{} ", ROWS[r]);
        for c in 0..8 {
            let v = board[r][c];
            let ch = if v == EMPTY {
                '.'
            } else if v == BLACK {
                'B'
            } else if v == WHITE {
                'W'
            } else {
                '?'
            };
            print!("{}", ch);
        }
        println!();
    }
}
const LETTERS: &str = "abcdefgh";

fn idx_in_letters(b: u8) -> (usize, bool) {
    let lc = b.to_ascii_lowercase();
    let bytes = LETTERS.as_bytes(); 
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == lc {
            return (i, true);
        }
        i += 1;
    }
    (0, false)
}

fn read_move_rc() -> (usize, usize, bool) {
    let mut s = String::new();
    let n = io::stdin().read_line(&mut s).unwrap_or(0);
    if n == 0 {
        return (0, 0, false); 
    }
    parse_move_two_letters(&s)
}
fn parse_move_two_letters(s: &str) -> (usize, usize, bool) {

    let mut first: usize = 8;
    let mut second: usize = 8;

    for b in s.bytes() {
        if b == b'\n' || b == b'\r' {
            break;
        }
        if b.is_ascii_whitespace() {
            continue;
        }

        let (idx, ok) = idx_in_letters(b);
        if !ok {
            return (0, 0, false);
        }

        if first == 8 {
            first = idx;
        } else if second == 8 {
            second = idx;
        } else {

            return (0, 0, false);
        }
    }

    let ok = first < 8 && second < 8;
    (first, second, ok)
}

fn main() {
    let mut board: Board = [[EMPTY; 8]; 8];
    init_board(&mut board);

    let mut player: u8 = BLACK;
    print_board(&board);
    loop {
        print!(
            "Enter move for colour {} (RowCol): ",
            if player == BLACK { "B" } else { "W" }
        );
        io::stdout().flush().expect("Failed to flush stdout.");

        
        let (r, c, ok) = read_move_rc();
        if !ok {
            println!("{INVALID_MSG}");
            print_board(&board);
            continue;
        }

        
        let flipped = apply_move(&mut board, player, r, c);
        if flipped == 0 {
            
            println!("{INVALID_MSG}");
            print_board(&board);
            continue;
        }

        
        print_board(&board);

        
        let mut next = opponent(player);

        if !has_any_move(&board, next) {

            let first_pass_label = if next == BLACK { "B" } else { "W" };
            next = opponent(next); 

 
            if !has_any_move(&board, next) {
 
                println!("{first_pass_label} player has no valid move.");
                println!(
                    "{} player has no valid move.",
                    if next == BLACK { "B" } else { "W" }
                );


                let b = count_discs(&board, BLACK);
                let w = count_discs(&board, WHITE);
                if b > w { println!("Black wins by {} points!", b - w); }
                else if w > b { println!("White wins by {} points!", w - b); }
                else { println!("Draw!"); }
                return;
            } else {

                println!("{first_pass_label} player has no valid move.");
                player = next;
                continue;
            }
        }


        player = next;
    }
}





