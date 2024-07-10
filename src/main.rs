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

    let mut row_count: u8 = 0;
    const MAX_ROW: u8  = 13;
    let compact_version = true;
    
    while row_count < MAX_ROW
    {
        row_count += 1;
        let red;
        let mut white = 0;
        if compact_version
        {
            let input = read_str();
            (red, white) = compare_answer(answer.clone(), input);
            println!("R {red} W {white}");
        }
        else
        {
            println!("-------------------------------");
            println!("\ntry {row_count}/{MAX_ROW}:");
            let input = read_str();
    
            let (red, white) = compare_answer(answer.clone(), input);
    
            println!("\nright number and place (red): {red}\nright number         (white): {white}");   
        }
        if white == 4
        {
            println!("\nyou won!\nScore: {row_count}");
            return;
        }
    }
    println!("You lose");
    println!("\nAnswer: {answer}");
}
