fn main() {
    let mut arr = [10, 20, 30, 40];

    let arr2: [i32; 4] = [10, 20, 30, 40]; // Explicitly specifying the type and size of the array

    //let arr3: [i32; 4];

    // arr3 = [10, 20, 30, 40]; // Initializing arr3 after declaration


    let arr3 = [0; 4]; // This will create an array of 4 elements, all initialized to 0

    println!("The value of arr is: {:?}", arr);
    println!("The value of arr2 is: {:?}", arr2);

    println!("The value of arr3 is: {:?}", arr3); // This will cause a compile-time error because arr3 is uninitialized

    println!("The first element of arr is: {}", arr[0]); // Accessing the first element of the array
    arr[0] = 100; // Mutating the first element of the array
    println!("The first element of arr after mutation is: {}", arr[0]); // Accessing the first element of the array after mutation
}