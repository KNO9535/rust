#[derive(Debug)]
enum InsertResult<T> {
    Added,
    Full(T),
}

#[derive(Debug)]
struct Bucket<T> {
    items: Vec<T>,
    capacity: usize,
}

impl<T> Bucket<T> {
    fn new(capacity: usize) -> Bucket<T> {
        Bucket {
            items: Vec::new(),
            capacity,
        }
    }

    fn add(&mut self, item: T) -> InsertResult<T> {
        if self.items.len() >= self.capacity {
            InsertResult::Full(item)
        }else {
            self.items.push(item);
            InsertResult::Added
        }
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn is_full(&self) -> bool {
        self.items.len() >= self.capacity
    }

}

impl Bucket<i32> {
    fn sum(&self) -> i32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item;
        }

        sum
    }
}

#[derive(Debug)]
struct Entry<K, V> {
    key: K,
    value: V,
}

impl<K, V> Entry<K,V> {
    fn replace_value<W>(self, new_value: W) -> Entry<K, W> {
        Entry {
            key: self.key,
            value: new_value,
        }
    }
}

fn first_element<T>(slice: &[T]) -> Option<&T> { 
    if slice.is_empty() {
        None
    }else {
        Some(&slice[0])
    }
}

fn main() {
    let mut num_bucket = Bucket::<i32>::new(2);
    println!("{:?}", num_bucket.add(10));
    println!("{:?}", num_bucket.add(20));
    println!("{:?}", num_bucket.add(30));
    println!("Suma: {}", num_bucket.sum());

    let mut str_bucket = Bucket::<String>::new(2);
    println!("{:?}", str_bucket.add(String::from("pierwszy")));
    println!("{:?}", str_bucket.add(String::from("drugi")));
    println!("Pop: {:?}", str_bucket.pop());

    let entry = Entry {
        key: "wiek",
        value: 25,
    };
    let updated_entry = entry.replace_value("dwadziescia piec");
    println!("{:?}", updated_entry);

    let numbers = [1, 2, 3];
    let words = ["kot", "pies"];
    println!("Pierwsza liczba: {:?}", first_element(&numbers));
    println!("Pierwsze slowo: {:?}", first_element(&words));
}
