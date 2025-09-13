use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {

  println!("猜数字游戏");

  let sercet_numer: u32 = rand::rng().random_range(1..=100);

  loop {
    let mut guess = String::new();    

    io::stdin().read_line(&mut guess).expect("读取输入失败");
    
    let guess: u32 = match guess.trim().parse() {
      Ok (num) => num,
      Err (_) => { 
        continue;
      }
    };

    match guess.cmp(&sercet_numer) {
      Ordering::Less => println!("太小了"),
      Ordering::Greater => println!("太大了"),
      Ordering::Equal => {
        println!("猜对了");
        break;
      }
    }
  }
  
}
