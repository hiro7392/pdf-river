use std::collections::BTreeMap;

#[derive(Debug,Clone,PartialEq)]
pub enum Object {
    Null,
    Boolean(bool),
    Integer(i64),
    Real(f64),
    Name(String),
    String(Vec<u8>),
    Array(Vec<Object>),
    Dictionary(BTreeMap<String,Object>),
    Reference {number:u32,generation:u16},
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_page_dictionary(){
        let contents = Object::Array(vec![Object::Reference {
            number: 9,
            generation: 0,
        }]);

        let mut dict = BTreeMap::new();
        dict.insert("Type".to_string(), Object::Name("Page".to_string()));
        dict.insert("Contents".to_string(),contents);

        let page = Object::Dictionary(dict);
        println!("{:?}",page);

        if let Object::Dictionary(d) = &page {
            assert_eq!(d.get("Type"),Some(&Object::Name("Page".to_string())));
        } else {
            panic!("Expected Object::Dictionary");
        }
    }
}