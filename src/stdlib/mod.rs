//! Standard library for CompiDotSpeed.
//!
//! Provides essential functions and types for Compi programs.

/// Standard library type definitions in Compi syntax.
pub const STDLIB_TYPES: &str = r#"
-- Option type for nullable values
type Option[a] =
  | Some a
  | None

-- Result type for error handling
type Result[a, e] =
  | Ok a
  | Err e

-- Ordering for comparisons
type Ordering =
  | Less
  | Equal
  | Greater
"#;

/// Standard library function signatures (for type checking).
pub const STDLIB_SIGNATURES: &[(&str, &str)] = &[
    // I/O
    ("say", "a -> ()"),
    ("ask", "String -> String"),

    // List operations
    ("length", "[a] -> Int"),
    ("head", "[a] -> Option[a]"),
    ("tail", "[a] -> [a]"),
    ("init", "[a] -> [a]"),
    ("last", "[a] -> Option[a]"),
    ("take", "Int -> [a] -> [a]"),
    ("drop", "Int -> [a] -> [a]"),
    ("reverse", "[a] -> [a]"),
    ("concat", "[[a]] -> [a]"),
    ("flatten", "[[a]] -> [a]"),
    ("zip", "[a] -> [b] -> [(a, b)]"),
    ("unzip", "[(a, b)] -> ([a], [b])"),

    // Higher-order list functions
    ("map", "(a -> b) -> [a] -> [b]"),
    ("filter", "(a -> Bool) -> [a] -> [a]"),
    ("fold", "(b -> a -> b) -> b -> [a] -> b"),
    ("fold_right", "(a -> b -> b) -> b -> [a] -> b"),
    ("reduce", "(a -> a -> a) -> [a] -> Option[a]"),
    ("any", "(a -> Bool) -> [a] -> Bool"),
    ("all", "(a -> Bool) -> [a] -> Bool"),
    ("find", "(a -> Bool) -> [a] -> Option[a]"),
    ("partition", "(a -> Bool) -> [a] -> ([a], [a])"),

    // Numeric
    ("sum", "[Int] -> Int"),
    ("product", "[Int] -> Int"),
    ("min", "[Int] -> Option[Int]"),
    ("max", "[Int] -> Option[Int]"),
    ("abs", "Int -> Int"),
    ("sqrt", "Float -> Float"),
    ("sin", "Float -> Float"),
    ("cos", "Float -> Float"),
    ("tan", "Float -> Float"),
    ("floor", "Float -> Int"),
    ("ceil", "Float -> Int"),
    ("round", "Float -> Int"),

    // String
    ("to_string", "a -> String"),
    ("parse_int", "String -> Option[Int]"),
    ("parse_float", "String -> Option[Float]"),
    ("split", "String -> String -> [String]"),
    ("join", "String -> [String] -> String"),
    ("trim", "String -> String"),
    ("to_upper", "String -> String"),
    ("to_lower", "String -> String"),
    ("chars", "String -> [Char]"),
    ("from_chars", "[Char] -> String"),

    // Option
    ("is_some", "Option[a] -> Bool"),
    ("is_none", "Option[a] -> Bool"),
    ("unwrap", "Option[a] -> a"),
    ("unwrap_or", "a -> Option[a] -> a"),
    ("map_option", "(a -> b) -> Option[a] -> Option[b]"),
    ("and_then", "(a -> Option[b]) -> Option[a] -> Option[b]"),

    // Result
    ("is_ok", "Result[a, e] -> Bool"),
    ("is_err", "Result[a, e] -> Bool"),
    ("unwrap_ok", "Result[a, e] -> a"),
    ("unwrap_err", "Result[a, e] -> e"),
    ("map_ok", "(a -> b) -> Result[a, e] -> Result[b, e]"),
    ("map_err", "(e -> f) -> Result[a, e] -> Result[a, f]"),

    // Function composition
    ("compose", "(b -> c) -> (a -> b) -> a -> c"),
    ("flip", "(a -> b -> c) -> b -> a -> c"),
    ("const", "a -> b -> a"),
    ("identity", "a -> a"),

    // Comparison
    ("compare", "a -> a -> Ordering"),
    ("equal", "a -> a -> Bool"),
    ("not_equal", "a -> a -> Bool"),
    ("less_than", "a -> a -> Bool"),
    ("greater_than", "a -> a -> Bool"),

    // Control
    ("panic", "String -> a"),
];

/// Standard library implementations in Compi.
pub const STDLIB_IMPL: &str = r#"
-- Identity function
let identity = x -> x

-- Constant function
let const = x -> y -> x

-- Function composition
let compose = f -> g -> x -> f (g x)

-- Flip arguments
let flip = f -> x -> y -> f y x

-- Map over a list
fun map f list = match list
  | [] -> []
  | [x, ..xs] -> f x :: map f xs

-- Filter a list
fun filter pred list = match list
  | [] -> []
  | [x, ..xs] ->
      if pred x
      then x :: filter pred xs
      else filter pred xs

-- Fold left
fun fold f acc list = match list
  | [] -> acc
  | [x, ..xs] -> fold f (f acc x) xs

-- Fold right
fun fold_right f acc list = match list
  | [] -> acc
  | [x, ..xs] -> f x (fold_right f acc xs)

-- Sum of integers
let sum = fold (x -> y -> x + y) 0

-- Product of integers
let product = fold (x -> y -> x * y) 1

-- Reverse a list
let reverse = fold (acc -> x -> x :: acc) []

-- Length of a list
fun length list = match list
  | [] -> 0
  | [_, ..xs] -> 1 + length xs

-- Any element satisfies predicate
fun any pred list = match list
  | [] -> false
  | [x, ..xs] -> if pred x then true else any pred xs

-- All elements satisfy predicate
fun all pred list = match list
  | [] -> true
  | [x, ..xs] -> if pred x then all pred xs else false

-- Find first matching element
fun find pred list = match list
  | [] -> None
  | [x, ..xs] -> if pred x then Some x else find pred xs

-- Take first n elements
fun take n list =
  if n <= 0 then []
  else match list
    | [] -> []
    | [x, ..xs] -> x :: take (n - 1) xs

-- Drop first n elements
fun drop n list =
  if n <= 0 then list
  else match list
    | [] -> []
    | [_, ..xs] -> drop (n - 1) xs

-- Zip two lists
fun zip xs ys = match (xs, ys)
  | ([], _) -> []
  | (_, []) -> []
  | ([x, ..xs'], [y, ..ys']) -> (x, y) :: zip xs' ys'

-- Flatten a list of lists
let flatten = fold (acc -> xs -> acc ++ xs) []

-- Concatenate with separator
fun join sep strs = match strs
  | [] -> ""
  | [x] -> x
  | [x, ..xs] -> x ++ sep ++ join sep xs

-- Range from a to b (exclusive)
fun range a b =
  if a >= b then []
  else a :: range (a + 1) b

-- Range from a to b (inclusive)
fun range_inclusive a b =
  if a > b then []
  else a :: range_inclusive (a + 1) b

-- Repeat a value n times
fun replicate n x =
  if n <= 0 then []
  else x :: replicate (n - 1) x

-- Option helpers
let is_some = opt -> match opt
  | Some _ -> true
  | None -> false

let is_none = opt -> match opt
  | Some _ -> false
  | None -> true

let unwrap_or = default -> opt -> match opt
  | Some x -> x
  | None -> default

let map_option = f -> opt -> match opt
  | Some x -> Some (f x)
  | None -> None

let and_then = f -> opt -> match opt
  | Some x -> f x
  | None -> None

-- Result helpers
let is_ok = res -> match res
  | Ok _ -> true
  | Err _ -> false

let is_err = res -> match res
  | Ok _ -> false
  | Err _ -> true

let map_ok = f -> res -> match res
  | Ok x -> Ok (f x)
  | Err e -> Err e

let map_err = f -> res -> match res
  | Ok x -> Ok x
  | Err e -> Err (f e)

-- Print with newline
let println = s -> say s

-- Read a line
let readline = ask ""

-- Absolute value
let abs = n -> if n < 0 then -n else n

-- Minimum of two values
let min2 = a -> b -> if a < b then a else b

-- Maximum of two values
let max2 = a -> b -> if a > b then a else b

-- Clamp a value to a range
let clamp = lo -> hi -> x ->
  if x < lo then lo
  else if x > hi then hi
  else x

-- Check if a number is even
let is_even = n -> n % 2 == 0

-- Check if a number is odd
let is_odd = n -> n % 2 != 0

-- GCD using Euclid's algorithm
fun gcd a b =
  if b == 0 then a
  else gcd b (a % b)

-- LCM
let lcm = a -> b -> (a * b) // gcd a b

-- Factorial
fun factorial n =
  if n <= 1 then 1
  else n * factorial (n - 1)

-- Fibonacci
fun fib n = match n
  | 0 -> 0
  | 1 -> 1
  | n -> fib (n - 1) + fib (n - 2)
"#;

/// Get the prelude (auto-imported) module contents.
pub fn prelude() -> &'static str {
    STDLIB_IMPL
}
