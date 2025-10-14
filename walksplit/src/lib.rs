//! A library to follow lifetime video of Jon

/// A type to split a string iteratively using iterator trait
#[derive(Debug)]
pub struct StrSplit<'haystack, D> {
    rest: Option<&'haystack str>,
    delimiter: D,
}

pub trait Delimiter {
    fn find_next(&self, s: &str) -> Option<(usize, usize)>;
}

impl<'haystack, D> StrSplit<'haystack, D> {
    /// Create a new `StrSplit`
    pub fn new(haystack: &'haystack str, delimiter: D) -> Self {
        Self {
            rest: Some(haystack),
            delimiter,
        }
    }
}

impl<'haystack, D> Iterator for StrSplit<'haystack, D>
where
    D: Delimiter,
{
    type Item = &'haystack str;
    fn next(&mut self) -> Option<Self::Item> {
        let rest = self.rest.as_mut()?;
        if let Some((delim_start, delim_end)) = self.delimiter.find_next(rest) {
            let until_delim = &rest[..delim_start];
            self.rest = Some(&rest[delim_end..]);
            Some(until_delim)
        } else {
            self.rest.take()
        }
    }
}

impl Delimiter for &str {
    fn find_next(&self, s: &str) -> Option<(usize, usize)> {
        s.find(self).map(|start| (start, start + self.len()))
    }
}

impl Delimiter for char {
    fn find_next(&self, s: &str) -> Option<(usize, usize)> {
        s.char_indices()
            .find(|(_, c)| c == self)
            .map(|(start, _)| (start, self.len_utf8()))
    }
}

pub fn until_char(s: &str, ch: char) -> &str {
    StrSplit::new(s, ch).next().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_works() {
        let haystack = "a b c d e";
        let letters = StrSplit::new(haystack, " ");
        assert_eq!(letters.collect::<Vec<_>>(), vec!["a", "b", "c", "d", "e"]);
    }

    #[test]
    fn tail() {
        let haystack = "a b c d ";
        let letters = StrSplit::new(haystack, " ");
        assert_eq!(letters.collect::<Vec<_>>(), vec!["a", "b", "c", "d", ""]);
    }

    #[test]
    fn test_until_char() {
        let haystack = "a b c d";
        assert_eq!(until_char(haystack, 'b'), "a ");
    }
}
