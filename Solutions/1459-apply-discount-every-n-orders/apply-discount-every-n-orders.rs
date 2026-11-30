
use std::collections::HashMap;
use std::cell::Cell;

struct Cashier {
    // Number of customers after which a discount is applied
    n: i32,

    // Discount percentage
    discount: i32,

    // Stores product ID -> product price
    prices: HashMap<i32, i32>,

    // Keeps track of the number of customers served
    // Cell allows us to modify the value even with &self
    customer_count: Cell<i32>,
}

impl Cashier {

    fn new(
        n: i32,
        discount: i32,
        products: Vec<i32>,
        prices: Vec<i32>
    ) -> Self {

        // Create a HashMap to store product prices
        let mut price_map = HashMap::new();

        // Pair each product ID with its corresponding price
        for i in 0..products.len() {
            price_map.insert(products[i], prices[i]);
        }

        // Initialize the Cashier object
        Cashier {
            n,
            discount,
            prices: price_map,
            customer_count: Cell::new(0),
        }
    }

    fn get_bill(
        &self,
        product: Vec<i32>,
        amount: Vec<i32>
    ) -> f64 {

        // Increment the number of customers served
        let count = self.customer_count.get() + 1;
        self.customer_count.set(count);

        // Calculate the original bill
        let mut bill: f64 = 0.0;

        for i in 0..product.len() {

            // Get the price of the current product
            let price = self.prices[&product[i]];

            // Multiply price by quantity and add to bill
            bill += (price * amount[i]) as f64;
        }

        // Apply discount to every nth customer
        if count % self.n == 0 {

            // Calculate the discounted bill
            bill *= (100 - self.discount) as f64 / 100.0;
        }

        // Return the final bill
        bill
    }
}
