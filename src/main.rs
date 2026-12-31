use winit::event_loop:EventLoop;

struct Person
{
    pid: i32,
    name: String,
    age: i32,
    height: f32
}

impl Person
{
    fn print(&self)
    {
        println!("Person: \n\tpid: {}\n\tname: {}\n\tage: {}\n\theight: {}", 
        self.pid, 
        self.name, 
        self.age, 
        self.height
        );
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    
    let p1 = Person
    {
        pid: i32::from(1),
        name: String::from("Alice"),
        age: i32::from(2026-2000),
        height: f32::from(182.88_f32)
    };

    println!("Hello, world!");
    p1.print();
}