use std::io::{Write, stdout};

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode},
};

use crate::{snake::snake_main, tetris::tetris_main};

mod common;
mod flappy_bird;
mod mine_sweeper;
mod snake;
mod tetris;
// Tic tac toe
// Battleship
// Pong

fn main() {
    enable_raw_mode().expect("Unable to enable raw mode");
    print!("\x1b[?1049h");
    loop {
        print!("\x1b[2J\x1b[H");
        println!("What game do you want to play?\r");
        println!("1) Tetris\r");
        println!("2) Flappy bird\r");
        println!("3) Snake\r");
        println!("4) Mine sweeper\r");
        print!(": ");
        let _ = stdout().flush();

        let selection = get_line_input();
        match selection.to_lowercase().trim() {
            "q" | "exit" | "quit" => break,
            "1" | "tetris" => tetris_main(),
            "2" | "flappy bird" => {}
            "3" | "snake" => snake_main(),
            "4" | "mine sweeper" => {}
            _ => println!("\"{selection}\" is not a valid option, \"exit\" to quit!"),
        }
    }
    // General clean up
    clean_up();
    let _ = stdout().flush();
}

fn clean_up() {
    // Move back to original buffer
    print!("\x1b[?1049l");
    disable_raw_mode().expect("Unable to disable raw mode");
}

fn get_line_input() -> String {
    let mut input = String::new();
    loop {
        match event::read().expect("Error while getting input") {
            Event::Key(KeyEvent {
                code: KeyCode::Char('c'),
                modifiers: KeyModifiers::CONTROL,
                kind: event::KeyEventKind::Press,
                ..
            }) => {
                panic!("program forcefully stopped")
            }
            Event::Key(KeyEvent {
                code: event::KeyCode::Char(c),
                modifiers: KeyModifiers::NONE,
                kind: event::KeyEventKind::Press,
                ..
            }) => {
                input.push(c);
                print!("{c}");
            }
            Event::Key(KeyEvent {
                code: event::KeyCode::Char(c),
                modifiers: KeyModifiers::SHIFT,
                kind: event::KeyEventKind::Press,
                ..
            }) => {
                input.push(c.to_ascii_uppercase());
                print!("{}", c.to_ascii_uppercase());
            }
            Event::Key(KeyEvent {
                code: event::KeyCode::Enter,
                ..
            }) => {
                break input;
            }
            Event::Key(KeyEvent {
                code: KeyCode::Backspace,
                ..
            }) => {
                if input.len() > 0 {
                    input = input.chars().take(input.len() - 1).collect();
                    print!("\x1b[1D \x1b[1D")
                }
            }
            _ => {}
        }
        _ = stdout().flush();
    }
}
