pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8
}

pub struct Screen {
    pub width: usize,
    pub height: usize, 
    pub pixels_vec: Vec<Color>
}

impl Screen {
    pub fn new(width: usize, height: usize) -> Self {
        let mut new_pix_vec: Vec<Color> = vec![];
        for _ in 0..width*height {
            new_pix_vec.push(Color {r: 0, g: 0, b: 0})
        }
        Self {
            width: width,
            height: height,
            pixels_vec: new_pix_vec
        }
    }

    fn build_pixel(&self, foreground: &Color, background: &Color) -> String {
        return format!("\x1b[38;2;{fr};{fg};{fb}m\x1b[48;2;{br};{bg};{bb}m▄\x1b[0m", fr=foreground.r, fg=foreground.g, fb=foreground.b, br=background.r, bg=background.g, bb=background.b);
    }

    pub fn print(&self) {
        // setup
        let mut index: u32 = 0;
        let mut colorindex = 0;

        // Form a string and build the screen on it
        let mut printable: String = "".to_string();
        for _ in (0..self.width*self.height).step_by(2) {
            printable += &self.build_pixel(
                &self.pixels_vec[(colorindex/2 + self.width) as usize],
                &self.pixels_vec[(colorindex/2 + 0000000000) as usize] );
            index += 1;
            colorindex += 2;
            if index >= self.width as u32 {printable += "\n"; index = 0; colorindex += self.width * 2}
        }

        // Print the string (screen)
        println!("{}", printable);
    }
}