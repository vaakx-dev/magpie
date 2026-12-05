use zeroize::Zeroizing;

use super::notice::Notice;
use magpie_engine::bitwarden::CipherId;

pub enum Outcome {
    Close,
    Manage,
    AddLogin,
    View(CipherId),
    Said(Notice),
}

pub enum Event {
    Done,
    Fill(CipherId),
    Generate,
    Generated(Zeroizing<String>),
    Said(Notice),
}
