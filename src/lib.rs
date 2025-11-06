use rustyline::{DefaultEditor, error::ReadlineError};

/// Runs a Read–Apply–Print Loop (RAPL) with the given state, prompt, and handler.
///
/// The handler returns an [`Action`] indicating whether to continue or exit.
pub fn run<S, F, E>(state: &mut S, prompt: &str, mut handler: F) -> Result<(), Error<E>>
where
    F: FnMut(&mut S, &str) -> Result<Action, E>,
{
    let mut editor = DefaultEditor::new().map_err(Error::ReadlineError)?;
    loop {
        let line = editor.readline(prompt).map_err(Error::ReadlineError)?;
        match handler(state, &line)? {
            Action::Continue => continue,
            Action::Exit => break Ok(()),
        }
    }
}

/// Errors that can occur during the RAPL.
#[derive(Debug)]
pub enum Error<E> {
    /// Error while reading input.
    ReadlineError(ReadlineError),
    /// Error raised by the user’s handler.
    HandlerError(E),
}

impl<E> From<E> for Error<E> {
    fn from(err: E) -> Self {
        Self::HandlerError(err)
    }
}

/// The action to take after handling a line of input.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// Continue the input loop.
    Continue,
    /// Exit the input loop gracefully.
    Exit,
}

/// Convenience: `Ok(Action::Continue)`
pub fn ok<E>() -> Result<Action, E> {
    Ok(Action::Continue)
}

/// Convenience: `Ok(Action::Exit)`
pub fn exit<E>() -> Result<Action, E> {
    Ok(Action::Exit)
}
