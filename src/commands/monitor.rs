use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn run() {
    use std::io::{Seek, SeekFrom};

    let mut file = File::open("Zookeeper_2k.log").expect("Failed to read file");
    file.seek(SeekFrom::End(0));

    use std::{thread, time::Duration};

    let mut reader = BufReader::new(file);

    loop {
        let mut line = String::new();

        let bytes = reader.read_line(&mut line).expect("Unable to read line");

        if bytes > 0 {
            print!("{}", line);
        } else {
            thread::sleep(Duration::from_millis(500));
        }
    }
}
