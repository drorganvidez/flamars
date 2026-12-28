use flamars::Feature;

fn main() {
    let pizza = Feature::new("Pizza")
        .with_child(Feature::new("Dough"))
        .with_child(Feature::new("Topping"));
    println!("{} has {} features", pizza.name, pizza.count());
}
