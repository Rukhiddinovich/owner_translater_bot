//! Terminalda tarjima yo‘nalishini tanlash va matnni o‘qish.

use std::io::{self, BufRead, IsTerminal, Write};

use first_rust_project::{Direction, LANGUAGES, client, translate};

fn main() -> io::Result<()> {
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut errors = io::stderr().lock();

    let client = client();
    let mut direction = Direction::default();
    let mut line = String::new();

    if interactive {
        writeln!(output, "Tarjimon · Matn MyMemory xizmatiga yuboriladi.")?;
        writeln!(
            output,
            "/lang ru      Tilni aniqlab, rus tiliga tarjima qilish"
        )?;
        writeln!(output, "/lang uz ru   O‘zbekchadan ruschaga tarjima qilish")?;
        writeln!(output, "/langs  Til kodlari   /exit  Chiqish")?;
    }

    loop {
        if interactive {
            let (from, to) = direction.codes();
            write!(output, "{from} → {to} > ")?;
            // Satr oxirida yangi qator yo‘q. Matnni kutishdan oldin uni ko‘rsatamiz.
            output.flush()?;
        }

        line.clear();
        if input.read_line(&mut line)? == 0 {
            break; // Ctrl+D yoki fayl oxiri.
        }

        let text = line.trim();
        match text {
            "/langs" => {
                write!(output, "{LANGUAGES}")?;
                continue;
            }
            "/exit" => break,
            "" => continue,
            _ => {}
        }

        // Xato buyruq berilsa, oldingi yo‘nalish saqlanadi.
        match Direction::from_command(text) {
            Some(Ok(next)) => direction = next,
            Some(Err(message)) => writeln!(errors, "{message}")?,
            None => match translate(&client, &direction, text) {
                Ok(result) => writeln!(output, "{result}")?,
                Err(message) => writeln!(errors, "{message}")?,
            },
        }
    }

    Ok(())
}
