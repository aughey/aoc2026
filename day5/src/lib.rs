use anyhow::Result;

pub mod parse;

type Number = u32;

#[derive(Debug, PartialEq)]
pub enum Button {
    Append(Number),
    Multiply(Number),
    Divide(Number),
    Replace(Number, Number),
    Oct,
    Bksp,
}

pub trait Compute {
    fn process(&self, input: Number) -> Result<Number>;
}

impl Compute for Button {
    fn process(&self, input: Number) -> Result<Number> {
        let new_value = match self {
            Button::Append(n) => input * 10 + n,
            Button::Multiply(n) => input * n,
            Button::Divide(n) => input / n,
            Button::Replace(a, b) => {
                let input = input.to_string();
                let a = a.to_string();
                let b = b.to_string();
                let input = input.replace(&a, &b);
                input.parse()?
            }
            Button::Oct => {
                let input = format!("{input:o}");
                input.parse()?
            }
            Button::Bksp => input / 10,
        };
        Ok(new_value)
    }
}

impl<T: Compute + ?Sized> Compute for &T {
    // Match the actual method name and signature in Compute:
    fn process(&self, value: u32) -> Result<u32> {
        T::process(*self, value)
    }
}

pub fn compute(start: Number, buttons: impl IntoIterator<Item = impl Compute>) -> Result<Number> {
    let mut accum = start;
    for b in buttons {
        accum = b.process(accum)?;
    }
    Ok(accum)
}

#[cfg(test)]
mod tests {
    use super::Button;
    use super::Compute;

    #[test]
    fn test_append() {
        assert_eq!(Button::Append(3).process(0).unwrap(), 3);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(Button::Multiply(11).process(123).unwrap(), 1353);
    }

    #[test]
    fn test_divide() {
        assert_eq!(Button::Divide(7).process(118).unwrap(), 16);
        assert_eq!(Button::Divide(7).process(16).unwrap(), 2);
    }

    #[test]
    fn test_replace() {
        assert_eq!(Button::Replace(1, 8).process(101).unwrap(), 808);
    }

    #[test]
    fn test_oct() {
        assert_eq!(Button::Oct.process(123).unwrap(), 173);
        assert_eq!(Button::Oct.process(173).unwrap(), 255);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(Button::Bksp.process(26).unwrap(), 2);
        assert_eq!(Button::Bksp.process(2).unwrap(), 0);
    }

    #[test]
    fn test_input() {
        let buttons = [
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Oct,
            Button::Bksp,
        ];

        let res = super::compute(0, buttons).unwrap();
        assert_eq!(res, 5);
    }
}
