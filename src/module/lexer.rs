//! A lexer for a definition of a KEGG module based on KEGG orthology groups (KO)

use std::str::CharIndices;
use std::iter::Peekable;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePosition {
    pub line: usize,
    pub column: usize,
}

impl SourcePosition {
    pub fn new(line: usize, column: usize) -> Self {
        SourcePosition { line, column }
    }
}

/// A KEGG module definition is composed of tokens that are either a module identifier (e.g., K00000),
/// a space ' ' meaning AND
/// a comma ',' meaning OR
/// a plus '+', corresponding to essential component
/// a minus '-', for optional component
/// a double minus '--' for missing optional component
/// or a newline, for mediator meaning AND 
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    ModuleIdentifier(String),
    And,
    Or,
    OpeningParenthesis,
    ClosingParenthesis,
    Plus,
    Minus,
    DoubleMinus,
    EndOfFile
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub token_kind: TokenKind,
    pub position: SourcePosition,
}

impl Token {

    fn new(token_kind: TokenKind, position: SourcePosition) -> Self {
        Token { token_kind: token_kind, position: position }
    }
}

#[derive(Debug)]
pub enum Error {
    UnclosedParenthesis {
        position: usize
    },
    InvalidCharacter {
        position: usize,
    }
}

pub struct Lexer<'a> {
    source_code: &'a str,
    chars: Peekable<CharIndices<'a>>,
    current_position: SourcePosition,
}

impl<'a> Lexer<'a> {

    /// Create a lexer
    pub fn new(expression: &'a String) -> Self {
        Lexer {     
            source_code: &expression,
            chars: expression.char_indices().into_iter().peekable(),
            current_position: SourcePosition { line: 1, column: 0 }
        }
    } 
    
    /// returns the current character and the its byte index, and moves to the
    /// next character
    fn next(&mut self) -> Option<(usize, char)> {
        let next = self.chars.next();

        // increment to the next position
        match next {
            Some(char_pos) => {
                if char_pos.1 == '\n' {
                    self.current_position.line += 1;
                    self.current_position.column = 1;
                } else {
                    self.current_position.column += 1;
                }
            }
            _ => {}
        }
        next
    }

    pub fn lex(&mut self) -> Result<Token, Error> {
        match self.next() {
            Some(char_pos) => {
                let position = self.current_position.clone();
                match char_pos.1 {
                    '\n' => {
                        // Skip trailing line break duplicates
                        while let Some(next_letter) = self.chars.peek() && next_letter.1 == '\n' {
                            self.next();
                        }
                        return Ok(Token::new(TokenKind::And, position));
                    },
                    ' ' => {
                        // Skip trailing space duplicates
                        while let Some(next_letter) = self.chars.peek() && next_letter.1 == ' ' {
                            self.next();
                        }
                        return Ok(Token::new(TokenKind::And, position));
                    },
                    ',' => {
                        return Ok(Token::new(TokenKind::Or, position));
                    },
                    '-' => {
                        if let Some(next_letter) = self.chars.peek() {
                            if next_letter.1 == '-' {
                                self.next();
                                return Ok(Token::new(TokenKind::DoubleMinus, position));
                            } 
                        } 
                        return Ok(Token::new(TokenKind::Minus, position));
                    },
                    '+' => {
                        return Ok(Token::new(TokenKind::Plus, position));
                    },
                    '(' => {
                        return Ok(Token::new(TokenKind::OpeningParenthesis, position));
                    },
                    ')' => {
                        return Ok(Token::new(TokenKind::ClosingParenthesis, position));
                    }
                    // Parse a KO identifier
                    letter => {
                        let mut token: String = String::new();
                        token.push(letter); 
                        while let Some(next_letter) = self.chars.peek() {
                            if next_letter.1.is_alphanumeric() || next_letter.1 == '_' {
                                token.push(next_letter.1);
                                self.next();
                            } else {
                                break;
                            }
                        }
                        return Ok(Token::new(TokenKind::ModuleIdentifier(token), position));
                    }
                }
            },
            None => {
                let position = self.current_position.clone();
                return Ok(Token::new(TokenKind::EndOfFile, position));
            }
        }
    } 
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple() {
        let module_definition = "K0000".to_string();
        let mut lexer = Lexer::new(&module_definition);
        let first_token = lexer.lex();
        assert_eq!(first_token.unwrap(), Token::new(TokenKind::ModuleIdentifier("K0000".to_string()), SourcePosition { line: 1, column: 1 }));
    }
}
