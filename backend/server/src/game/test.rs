#[cfg(test)] // Only compile when running tests
mod tests
{
    use crate::game::state::{*, Color::*, Shape::*, Shading::*};
    use crate::game::logic::is_valid_set;

    #[test]
    fn detect_valid_set()
    {
        let cards = [
            Card {
                id: 0,
                number: 1,
                color: Color1,
                shape: Shape1,
                shading: Shading1
            },
            Card {
                id: 1,
                number: 1,
                color: Color2,
                shape: Shape1,
                shading: Shading2
            },
            Card {
                id: 2,
                number: 1,
                color: Color3,
                shape: Shape1,
                shading: Shading3
            },
        ];

        assert!(is_valid_set(&cards));
    }

    #[test]
    fn detect_invalid_set()
    {
        let cards = [
            Card {
                id: 0,
                number: 1,
                color: Color1,
                shape: Shape1,
                shading: Shading1
            },
            Card {
                id: 1,
                number: 1,
                color: Color2,
                shape: Shape1,
                shading: Shading2
            },
            Card {
                id: 2,
                number: 1,
                color: Color3,
                shape: Shape1,
                shading: Shading2
            },
        ];

        assert!(!is_valid_set(&cards));
    }
}
