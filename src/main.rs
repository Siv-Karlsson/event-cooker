use evt3_core::{CdEvent, Evt3Decoder};
use std::env;
use std::io::{BufWriter, Write};
use std::path;
use std::fs;

enum Format  {
    Binary,
    Text,
    TextHex
}

impl Format {
    fn from(text: &str) -> Result<Self, String> {
        match text {
            "binary" => Ok(Format::Binary),
            "text" => Ok(Format::Text),
            "text_hex" => Ok(Format::TextHex),
            _ => Err(String::from("Invalid format"))
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let path_in = path::Path::new(&args[1]);
    let format = Format::from(args.get(2).map_or("text", |x| x.as_str())).unwrap();

    let mut decoder = Evt3Decoder::new();
    let decoded = decoder.decode_file(path_in).expect("Failed decoding file");
    let path_out = path::Path::new(path_in.file_stem().unwrap()).with_extension("cooked");
    let mut writer = BufWriter::new(fs::File::create(path_out).expect("Failed to create file"));
    println!("Processing {} events...", decoded.cd_events.len());
    for event in decoded.cd_events {
        match format {
            Format::Text => { write_event_text(&event, &mut writer, false); },
            Format::Binary => { write_event_binary(&event, &mut writer) }
            Format::TextHex => { write_event_text(&event, &mut writer, true); }
        }
    }
    println!("Done!");
}

fn write_event_text(event: &CdEvent, writer: &mut BufWriter<fs::File>, use_hex: bool) {
    let polarity_sign = match event.polarity {
        0 => "-",
        _ => "+"
    };
    let bytes = match use_hex {
        true => format!("{x:#x}\t{y:#x}\t{p}\t{t:#x}\n", x=event.x, y=event.y, p = polarity_sign, t = event.timestamp).into_bytes(),
        false => format!("{x:}\t{y:}\t{p}\t{t:}\n", x=event.x, y=event.y, p = polarity_sign, t = event.timestamp).into_bytes(),
    };
    let num_bytes_written = writer.write(&bytes).unwrap();
    if num_bytes_written < bytes.len() {
        panic!("Partial write");
    }
}

fn write_event_binary(event: &CdEvent, writer: &mut BufWriter<fs::File>) {
   let mut bytes = [0u8; 13];
   bytes[0..=1].copy_from_slice(&event.x.to_ne_bytes());
   bytes[2..=3].copy_from_slice(&event.y.to_ne_bytes());
   bytes[4] = event.polarity;
   bytes[5..=12].copy_from_slice(&event.timestamp.to_ne_bytes());
   let num_bytes_written = writer.write(&bytes).unwrap();
   if num_bytes_written < 13 {
       panic!("Partial write")
   }
}
