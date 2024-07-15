use rand::prelude::*;


fn read_str() -> String
{
    let mut inner = String::new();
    std::io::stdin().read_line(&mut inner).expect("A String");
    inner.trim().split_at(4).0.to_string()
}


fn compare_answer(mut answer: String, mut input: String) -> (u8, u8)
{
    let (mut red, mut white) = (0, 0);

    let mut remove_indices: Vec<usize> = vec![];
    
    for (index, (left, right)) in answer.chars().zip(input.chars()).enumerate()
    {
        if left == right
        {
            remove_indices.push(index);
        }
    }

    remove_indices.reverse();
    for i in remove_indices
    {
        answer.remove(i);
        input.remove(i);
        red += 1;
    }

    for c in input.chars()
    {
        if answer.contains(c)
        {
            white += 1;
        }
    }
    
    (red, white)
}

fn main() {
    
    let answer = format!("{}{}{}{}",
    rand:: thread_rng().gen_range(1..=8),
    rand::thread_rng().gen_range(1..=8),
    rand::thread_rng().gen_range(1..=8),
    rand::thread_rng().gen_range(1..=8));
    
    for row_count in 0..14
    {
        let (red, white) = compare_answer(answer.clone(), read_str());
        
        println!("{red}|{white}");
        
        if red == 4
        {
            println!("\nyou won!\nScore: {row_count}");
            return;
        }
    }
    println!("You lose");
    println!("\nAnswer: {answer}");
}
