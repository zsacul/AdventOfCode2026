use super::tools;
use std::collections::HashSet;

enum Button {
    None,
    Value(char),
    Mul(usize),
    Div(usize),
    Oct,
    Replace((char,char)),
    Delete,    
}

fn button(state:String,button:&Button)->String
{
    match button
    {
        Button::Oct                          => { 
                                                    let x = state.parse::<usize>().unwrap(); 
                                                    let ns = format!("{:o}",x).to_string();
                                                    if ns.len()>4 { state } else { ns }
                                                },
        Button::Delete                       => { if state.len()>1 { state[..state.len()-1].to_string() } else { "0".to_string() } },
        Button::Replace((a,b)) => { state.replace(a.to_string().as_str(),b.to_string().as_str())     }
        Button::Div(v) => {
                                    let n = state.parse::<usize>().unwrap();
                                    (n/v).to_string()
                                  }
        Button::Mul(v) => {
                                    let n = state.parse::<usize>().unwrap();
                                    let ns = (n*v).to_string();
                                    if ns.len()>4 { state } else { ns }
                                  }
        Button::None           => state,
        Button::Value(s)=> { if state=="0" {s.to_string()} 
                                             else 
                                             { 
                                                if state.len()>=4 { state }
                                                             else { format!{"{state}{s}"} }
                                             }},
    }
}

fn cnt(hash:&mut HashSet<usize>,state:String,i:usize,level:usize,max_level:usize,buttons:&Vec<Button>)
{
    let state = button(state, &buttons[i]);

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

fn get_buttons(buttons:&Vec<String>)->Vec<Button>
{
    buttons.iter()
           .map( |button|
        {
            let s = tools::str_get_between(button.as_str(),"[","]");

            match s
            {
                                      "oct" => { Button::Oct    },
                                     "bksp" => { Button::Delete },
                x if x.contains("->") => {
                                                 let num = tools::split_to_string(x,"->");
                                                 Button::Replace((num[0].chars().next().unwrap(),
                                                                 num[1].chars().next().unwrap()))                                                                
                                               }
                x if x.starts_with("/") => {                                            
                                                 let d = x[1..].parse::<usize>().unwrap();                                            
                                                 Button::Div(d)
                                                 }
                x if x.starts_with("*") => {
                                                 let d = x[1..].parse::<usize>().unwrap();
                                                 Button::Mul(d)
                                                 }
                                             "" => Button::None,
                                        x => Button::Value(x.chars().next().unwrap()),
            }
        }
    ).collect::<Vec<Button>>()

}

fn count(line:String,max_presses:usize)->usize
{
    //[9] [*9] [/2] [1->9] [oct] [bksp]
    let mut buttons = tools::split_to_string(line.as_str()," ");
    buttons.push("[]".to_string());

    //tools::str_get_between(button.as_str(),"[","]")

    let mut hash : HashSet<usize> = HashSet::new();
    
    for i in 0..buttons.len()
    {
        cnt(&mut hash,"0".to_string(),i,0,max_presses,&get_buttons(&buttons));
    }

    hash.iter().sum()
}

pub fn part1(data:&[String])->usize
{
    count(data[0].to_string(),3)    
}

pub fn part2(data:&[String])->usize
{  
    count(data[0].to_string(),9)    
    
}
//35847176
//39246581
//40084068

//Day5
//part1: 26341
//part2: 40084068
//Elapsed: 1305.0111 secs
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



