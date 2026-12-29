#[derive(Debug,Clone,PartialEq)]
pub enum Token {
    DictStart,
    DictEnd,
    ArrayStart,
    ArrayEnd,
    Name(String),
    Integer(i64),
    Real(f64),
    Keyword(String),
}

pub struct Lexer<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Lexer{data, pos: 0}
    }

    pub fn next_token(&mut self) -> Result<Option<Token>,String>{
        self.skip_whitespace();

        let Some(&b) = self.data.get(self.pos) else {
            return Ok(None);
        };
        let next = self.data.get(self.pos + 1);

        let token = match b {
            b'<' if next == Some(&b'<') => {
                self.pos += 2;
                Token::DictStart
            }
            b'>' if next == Some(&b'>') => {
                self.pos += 2;
                Token::DictEnd
            }
            b'[' =>{
                self.pos += 1;
                Token::ArrayStart
            }
            b']' => {
                self.pos += 1;
                Token::ArrayEnd
            }
            b'/' => {
                self.pos +=1;
                Token::Name(self.read_word())
            }
            b'0'..= b'9' | b'+' | b'-' | b'.' => self.read_number()?,
            b'a'..= b'z' | b'A' ..=b'Z' => Token::Keyword(self.read_word()),
            _ => return Err(format!("Unexpected at {} bytes: {:?}",self.pos,b as char)),
        };

        Ok(Some(token))
    }

    fn skip_whitespace(&mut self){
        while self.pos < self.data.len() && Self::is_whitespace(self.data[self.pos]){
            self.pos +=1;
        }
    }

    fn read_word(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.data.len() {
            let b = self.data[self.pos];
            if Self::is_whitespace(b) || Self::is_delimiter(b) {
                break;
            }
            self.pos +=1;
        }
        String::from_utf8(self.data[start..self.pos].to_vec()).unwrap()
    }

    fn read_number(&mut self) -> Result<Token,String> {
        let word = self.read_word();
        if let Ok(n) = word.parse::<i64>(){
            return Ok(Token::Integer(n));
        }
        match word.parse::<f64>() {
            Ok(n) => Ok(Token::Real(n)),
            Err(_) =>Err(format!("It's not number {} bytes: {:?}",self.pos,word)),
        }
    }

    fn is_delimiter(b: u8) -> bool {
        matches!(
            b,
             b'<' | b'>' | b'[' | b']' | b'/' | b'(' | b')' | b'{' | b'}' | b'%'
        )
    }

    fn is_whitespace(b: u8) -> bool {
        matches!(b, b' ' | b'\n' | b'\r' | b'\t' | 0x0c | 0x00)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_page_dictionary(){
        let mut lexer = Lexer::new(b"<</Type/Page/Contents[9 0 R]>>");

        let mut tokens = Vec::new();
        while let Some(token) = lexer.next_token().unwrap() {
            println!("{:?}",token);
            tokens.push(token);
        }

        assert_eq!(
            tokens,
            vec![
                Token::DictStart,
                Token::Name("Type".to_string()),
                Token::Name("Page".to_string()),
                Token::Name("Contents".to_string()),
                Token::ArrayStart,
                Token::Integer(9),
                Token::Integer(0),
                Token::Keyword("R".to_string()),
                Token::ArrayEnd,
                Token::DictEnd,
            ]
        )
    }
}