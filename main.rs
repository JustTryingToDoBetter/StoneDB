

fn put_data(arr: &mut Vec<String>, value: &str) {
    if arr.is_empty(){
        arr.push(value.to_string());
        println!("Data added: {}", value);
    } else {
        println!("Array already has data, cannot add more.");
    }
}

fn get_data(arr: &Vec<String>) {
    if let Some(name) = arr.first() {
        println!("get name: {}", name);
    } else {
        println!("No name found");
    }

}

fn main() {
    let mut arr = Vec::new();
    let name = "Jaydin";
    put_data(&mut arr, name);
    get_data(&arr);
}
