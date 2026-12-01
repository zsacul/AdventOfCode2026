use std::collections::HashMap;

fn count(data:&[String])->Vec<(usize,usize)>
{
    let mut h : HashMap<usize,usize> = HashMap::new();

    for line in data      
    {
        *h.entry(line.parse::<usize>().unwrap()).or_insert(0)+=1;
    }

    h.into_iter().collect()
}

fn product_top_3(vec:Vec<(usize,usize)>)->usize
{
    vec.iter()
       .take(3)
       .map(|a| &a.0)
       .product()
}

fn part1(data:&[String])->usize
{
    let mut vec : Vec<(usize,usize)> = count(data);
    vec.sort_by(|a,b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));    
    product_top_3(vec)
}

fn part2(data:&[String])->usize
{
    let mut vec : Vec<(usize,usize)> = count(data);    
    vec.sort_by(|a,b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    product_top_3(vec)
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day1");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[allow(unused)]
fn get_test_data()->Vec<String>
{
   vec![
        "57".to_string(),
        "57".to_string(),
        "55".to_string(),
        "57".to_string(),
        "76".to_string(),
        "78".to_string(),
        "57".to_string(),
        "45".to_string(),
        "43".to_string(),
        "78".to_string(),
        "43".to_string(),
        "76".to_string(),
        "43".to_string(),
        "78".to_string(),
        "57".to_string(),
        "45".to_string(),
        "57".to_string(),
        "76".to_string(),
        "43".to_string(),
        "43".to_string(),
        "76".to_string(),
    ]     
}

#[test]
fn test1()
{
    assert_eq!(part1(&get_test_data()),186276);
}

#[test]
fn test2()
{
    assert_eq!(part2(&get_test_data()),193050);
}

