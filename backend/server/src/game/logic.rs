use crate::game::state::Card;

pub fn is_valid_set(cards:&[Card; 3]) -> bool
{
    let [a, b, c] = cards;

    return valid_attr_helper(a.number, b.number, c.number)
        && valid_attr_helper(a.color, b.color, c.color)
        && valid_attr_helper(a.shape, b.shape, c.shape)
        && valid_attr_helper(a.shading, b.shading, c.shading); 
}

fn valid_attr_helper<T:PartialEq>(x:T, y:T, z:T) -> bool
{
    return (x == y && y == z) || (x != y && x != z && y != z);
}
