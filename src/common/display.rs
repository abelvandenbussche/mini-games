/// A couple of predefined colors that can be converted to the `color` tuple struct
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum PredifinedColors {
    White,
    Black,
    Red,
    Blue,
    Green,
    Yellow,
    Aqua,
    Purple,
}

/// A tuple struct that represents a RGB value
pub struct Color(u8, u8, u8);

impl From<PredifinedColors> for Color {
    fn from(value: PredifinedColors) -> Self {
        match value {
            PredifinedColors::Red => Self(255, 0, 0),
            PredifinedColors::Green => Self(0, 255, 0),
            PredifinedColors::Blue => Self(0, 0, 255),
            PredifinedColors::Aqua => Self(0, 255, 255),
            PredifinedColors::Yellow => Self(255, 255, 0),
            PredifinedColors::Purple => Self(255, 0, 255),
            PredifinedColors::White => Self(255, 255, 255),
            PredifinedColors::Black => Self(0, 0, 0),
        }
    }
}

impl Color {
    /// Converts the color to a background color escape sequence
    pub fn into_background(&self) -> String {
        format!("\x1b[48;2;{};{};{}m", self.0, self.1, self.2)
    }

    /// Converts the color to a foreground color escape sequence
    pub fn into_foreground(&self) -> String {
        format!("\x1b[38;2;{};{};{}m", self.0, self.1, self.2)
    }
}

/// Returns the foreground to its default color
pub const DEFAULT_FOREGROUND_ESCAPE: &str = "\x1b[39m";
/// Returns the background to its default color
pub const DEFAULT_BACKGROUND_ESCAPE: &str = "\x1b[49m";

/// Represents a colored terminal cell
pub struct Cell {
    text: char,
    foreground: Color,
    background: Color,
}

/// A frame that is made up of rows of cells
/// This frame can be turned into a drawable string
pub struct Frame {
    cells: Vec<Vec<Cell>>,
}

impl Frame {
    /// Draws the frame to the terminal buffer clearing everything
    pub fn create_drawable(&self) -> String {
        let mut output = String::new();
        let mut previous_color = Color::from(PredifinedColors::Black);
        for row in &self.cells {
            for cell in row {
                output.push(cell.text);
            }
        }
        output
    }
}
