use crate::{model::Widget, Model};
use std::io::{self, BufRead, Write};

impl Model {
    /// Render the screen after each input line. Button numbers start at 1.
    /// Unknown events leave the counter unchanged. Quit with q or EOF.
    pub fn preview(&self, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
        let mut value = self.start();
        let mut lines = input.lines();
        loop {
            for node in &self.root.children {
                match &node.widget {
                    Widget::Text(text, ..) => writeln!(output, "{text}")?,
                    Widget::Counter(_) => writeln!(output, "  {value}")?,
                    Widget::Button(text, id) => writeln!(output, "[{}] {text}", id.event())?,
                }
            }
            writeln!(output, "Enter button number or q")?;
            output.flush()?;
            let Some(line) = lines.next() else { break };
            let line = line?;
            if line.trim() == "q" {
                break;
            }
            if let Some(binding) = line
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(|i| i.checked_sub(1))
                .and_then(|i| self.actions.get(i))
            {
                value = binding.action.apply(value, self.initial(binding.target));
            }
        }
        Ok(())
    }
}
