use uuid::Uuid;                         

#[derive(Debug)]
struct Message {
    id: Uuid,                           
    sender: String,
    text: String,
    hops_left: u8,
}

fn main() {
    let mut message = Message {
        id: Uuid::new_v4(),             
        sender: String::from("Daaf"),
        text: String::from("Hoi, is er iemand?"),
        hops_left: 7,
    };

    message.hops_left = 6;

    println!("{} zegt: {}", message.sender, message.text);
    println!("{message:?}");
}