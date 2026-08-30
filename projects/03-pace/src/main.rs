use std::collections::HashMap;

// Declaring constants is handled in the constants section of
// Chapter 3.1 Variables and Mutability. I think about the size
// of the data being used, and select a data type just large enough
// to cover the value, and no larger. This includes considering the
// largest value the label will ever hold.
const STARTING_CHAPTER: i8 = 3;
const ENDING_CHAPTER: i8 = 20;
const DAYS_PER_CHAPTER: f32 = 3.5;

// Given a starting chapter number
// Given an ending chapter number
// Given how many days will be spent in each chapter
// Given the number of days we have to read all chapters in the range
// Determine if the reading goal is achievable.
fn finish_book_by_deadline(days_to_complete: i8) -> bool {
    // We need to count the current chapter we're on which is why we add +1
    // to the end. Otherwise, we're working with a number 1 less than the total
    // to read
    let num_chapters_to_read: i8 = ENDING_CHAPTER - STARTING_CHAPTER + 1;

    // Divide days to complete by days per chapter
    // This gives you an idea of how many chapters
    // you should be able to complete in the allotted time
    // Casting isn't covered in chapter 3. This is something
    // I'm aware of as a senior software engineer. I'm using this here
    let chapters_possible: f32 = f32::from(days_to_complete) / DAYS_PER_CHAPTER;

    println!(
        "How many chapters are possible to read in the given time? {}",
        chapters_possible
    );

    // It's possible to finish the book in the time allotted if the
    // theoretical number of chapters possible to read is greater than
    // or equal to the actual number of chapters to read
    // Clippy made me aware I could remove both the return statement and
    // closing semicolon here.
    chapters_possible >= f32::from(num_chapters_to_read)
}

fn main() {
    // Debugging statements that allows me to see the value of whatever
    // is attached to specific "labels". I will use the term "label" to
    // mean the human readable "name" I give a value in context of code.
    // That could be a constant, a static, or a variable.
    // I ran into my first code smell. I added "\n" to a print! fn call.
    // Clippy said, "use println! instead". Good to know.
    // println!("Chapters per Week: {}", CHAPTERS_PER_WEEK);
    // println!("Starting Chapter: {}", STARTING_CHAPTER);
    // println!("Endng Chapter: {}", ENDING_CHAPTER);
    // println!(
    //     "How many days do I have to complete each chapter per week? {}",
    //     DAYS_PER_CHAPTER
    // );

    // As a software engineer with 14 years of experience, I knew about
    // hashmaps beforehand. I know this is "skipping ahead" of Chapter 3.
    // However, I feel like this a better way to handle datetime operations
    // before officially reaching for the idiomatic way Rust handles datetime.
    // The thought here is: how do beginners usually start? They hardcode
    // a lot of things. We will start there, and as we learn Rust, we'll move
    // more and more into idiomatic Rust.
    let month_data = [("August", 31), ("September", 30), ("October", 31)];
    let days_per_month: HashMap<_, _> = month_data.into_iter().collect();

    // Calculate the days to complete the reading.
    // The calculation subtracts the current day number in the current month
    // from the total days in the current month. Then, whatever months are
    // remaining - their total days get added to that number.
    // Starting my goal on August 29th means the goal is achieveable.
    // Starting later means my goal is not.
    let month_name = "August";
    let month_day_number = 29;
    // Since this is hardcoded, this could cause code smell and logical errors.
    // You want to use an appropriately implemented datetime function to do this calculation
    // so you don't forget to update the calculation as time progresses.
    let num_days_remaining = (days_per_month[month_name] - month_day_number)
        + days_per_month["September"]
        + days_per_month["October"];

    // The target date from my SMART goal is October 31st.
    // This is why this version works.
    println!(
        "Can I finish the Rust book by the deadline? {}",
        finish_book_by_deadline(num_days_remaining)
    )
}
