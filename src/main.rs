use rand::prelude::*;


fn read_str() -> String
{
    let mut inner = String::new();
    std::io::stdin().read_line(&mut inner).expect("A String");
    inner.replace_range((4.min(inner.len())).., "");
    return inner;
}

fn compare_answer(mut answer: String, mut input: String) -> (u8, u8)
{
    let (mut red, mut white) = (0, 0);

    let mut remove_indices: Vec<usize> = vec![];
    
    for (index, (left, right)) in
    answer.chars().zip(input.chars()).enumerate()
    {
        if left == right
        {
            remove_indices.insert(0, index);
        }
    }

    loop
    {
        let index = remove_indices.pop();
        if index.is_some()
        {
            break;
        }
        answer.remove(index);
        input.remove(index);
        red += 1;
    }

    assert!(answer.len() == input.len());
    let count = answer.len();

    let mut left_flag: Vec<bool> = vec![];
    let mut right_flag: Vec<bool> = vec![];
    
    for _ in 0..count
    {
        left_flag.push(false);
        right_flag.push(false);
    }

    for left_index in 0..count
    {
        if left_flag[left_index] != false
        {
            continue;
        }

        for right_index  in 0..count
        {
            if right_flag[right_index] != false
            {
                continue;
            }

            if answer[left_index..=left_index] == input[right_index..=right_index]
            {
                left_flag[left_index] = true;
                right_flag[right_index] = true;
                white += 1;
            }
        }
    }
    
    (red, white)
}

fn main() {
    
    let answer = format!("{}{}{}{}",
        rand::thread_rng().gen_range(1..=8),
        rand::thread_rng().gen_range(1..=8),
        rand::thread_rng().gen_range(1..=8),
        rand::thread_rng().gen_range(1..=8));

    for row_count in 1..14
    {
        let input = read_str();
        let (red, white) = compare_answer(answer.clone(), input);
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
