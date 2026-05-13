fn main() {


    println!("{}" , match_coin(Coin::Quarter(States::NewYork)));
}

#[derive(Debug)]
enum States {
    Alaska,
    NewYork
}
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(States),
}

fn match_coin(coin:Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) =>{
            println!("Coin from {:?}" , state);
            25
        },
        
    }
}
