use super::{Input, KeyCode};

pub(super) fn us(code: KeyCode, shift: bool, caps_lock: bool) -> Input {
    use KeyCode::*;

    let (normal, shifted) = match code {
        A => ('a', 'A'),
        B => ('b', 'B'),
        C => ('c', 'C'),
        D => ('d', 'D'),
        E => ('e', 'E'),
        F => ('f', 'F'),
        G => ('g', 'G'),
        H => ('h', 'H'),
        I => ('i', 'I'),
        J => ('j', 'J'),
        K => ('k', 'K'),
        L => ('l', 'L'),
        M => ('m', 'M'),
        N => ('n', 'N'),
        O => ('o', 'O'),
        P => ('p', 'P'),
        Q => ('q', 'Q'),
        R => ('r', 'R'),
        S => ('s', 'S'),
        T => ('t', 'T'),
        U => ('u', 'U'),
        V => ('v', 'V'),
        W => ('w', 'W'),
        X => ('x', 'X'),
        Y => ('y', 'Y'),
        Z => ('z', 'Z'),

        Digit1 => ('1', '!'),
        Digit2 => ('2', '@'),
        Digit3 => ('3', '#'),
        Digit4 => ('4', '$'),
        Digit5 => ('5', '%'),
        Digit6 => ('6', '^'),
        Digit7 => ('7', '&'),
        Digit8 => ('8', '*'),
        Digit9 => ('9', '('),
        Digit0 => ('0', ')'),

        Grave => ('`', '~'),
        Minus => ('-', '_'),
        Equal => ('=', '+'),
        LeftBracket => ('[', '{'),
        RightBracket => (']', '}'),
        Backslash => ('\\', '|'),
        Semicolon => (';', ':'),
        Apostrophe => ('\'', '"'),
        Comma => (',', '<'),
        Period => ('.', '>'),
        Slash => ('/', '?'),
        Space => (' ', ' '),

        _ => return Input::Key(code),
    };

    let use_shifted = if normal.is_ascii_alphabetic() {
        shift ^ caps_lock
    } else {
        shift
    };

    Input::Char(if use_shifted { shifted } else { normal })
}
