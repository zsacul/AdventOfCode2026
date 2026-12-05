use super::tools;
use std::collections::HashSet;

fn push(state:&str,buttons:&Vec<&str>)->String
{
    let mut state = state.to_string();

    for b in buttons
    {
        state = button(state,b.to_string());
    }
    state.to_string()
}

fn button(state:String,button:String)->String
{
    let old_state = state.clone();
    let new_state = 
    match tools::str_get_between(button.as_str(),"[","]")
    {
                              "oct" => { let x = state.parse::<usize>().unwrap(); format!("{:o}",x).to_string() },
                             "bksp" => { if state.len()>1 { state[..state.len()-1].to_string() } else { "0".to_string() } },
        x if x.contains("->") => {
                                            let num = tools::split_to_string(x,"->");
                                            state.replace(num[0].as_str(),num[1].as_str())
                                       }
        x if x.starts_with("/") => {
                                            let n = state.parse::<usize>().unwrap();
                                            let d = x[1..].parse::<usize>().unwrap();
                                            (n/d).to_string()
                                       }
        x if x.starts_with("*") => {
                                            let n = state.parse::<usize>().unwrap();
                                            let d = x[1..].parse::<usize>().unwrap();
                                            (n*d).to_string()
                                       }
                                       "" => state,
                                  x => { if state=="0" {x.to_string()} else { format!{"{state}{x}"}}},
    };

    if new_state.len()>4 { old_state.to_string() } else { new_state.to_string() }
}

fn cnt(hash:&mut HashSet<usize>,state:String,i:usize,level:usize,max_level:usize,buttons:&Vec<String>)
{
    let state = button(state, buttons[i].clone());

    let v = state.parse::<usize>().unwrap();
    hash.insert(v);

    if level<max_level-1
    {
        for i in 0..buttons.len()
        {
            cnt(hash,state.to_string(),i,level+1,max_level,buttons);
        }
    }
}

fn count(line:String,max_presses:usize)->usize
{
    //[9] [*9] [/2] [1->9] [oct] [bksp]
    let mut buttons = tools::split_to_string(line.as_str()," ");
    buttons.push("[]".to_string());

    let mut hash : HashSet<usize> = HashSet::new();
    
    for i in 0..buttons.len()
    {
        cnt(&mut hash,"0".to_string(),i,0,max_presses,&buttons);
    }

    hash.iter().sum()
}

pub fn part1(data:&[String])->usize
{
    count(data[0].to_string(),3)    
}

pub fn part2(data:&[String])->usize
{  
    count(data[0].to_string(),10)    
    
}
//35847176
//39246581
#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day5");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[test]
fn test1_1()
{
    assert_eq!(push("0",&vec![]),"0");
    assert_eq!(push("0",&vec!["[3]"]),"3");
    assert_eq!(push("0",&vec!["[3]","[3]"]),"33");
    assert_eq!(push("0",&vec!["[3]","[3]","[3]"]),"333");
}

#[test]
fn test1_2()
{
    assert_eq!(push("0"  ,&vec!["[*11]"]),"0");
    assert_eq!(push("123",&vec!["[*11]"]),"1353");
}

#[test]
fn test1_3()
{
    assert_eq!(push("118",&vec!["[/7]"]),"16");
    assert_eq!(push("118",&vec!["[/7]","[/7]"]),"2");
}

#[test]
fn test1_4()
{

    assert_eq!(push("101",&vec!["[1->8]"]),"808");
    assert_eq!(push("0",&vec!["[0->8]"]),"8");
}

#[test]
fn test1_5()
{

    assert_eq!(push("123",&vec!["[oct]"]),"173");
    assert_eq!(push("123",&vec!["[oct]","[oct]"]),"255");
}

#[test]
fn test1_6()
{

    assert_eq!(push("7" ,&vec!["[bksp]"]),"0");
    assert_eq!(push("26",&vec!["[bksp]"]),"2");
    assert_eq!(push("26",&vec!["[bksp]","[bksp]"]),"0");
    assert_eq!(push("26",&vec!["[bksp]","[bksp]","[bksp]"]),"0");
}

#[test]
fn test1_7()
{
    assert_eq!(count("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string(),3),4268);
}

#[test]
fn test2_1()
{
    assert_eq!(count("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string(),10),35332647);
}



