# CompiDotSpeed Language Reference

## Philosophy

CompiDotSpeed (or "Compi" for short) is designed around three principles:
1. **Readable like prose** - Code should read naturally
2. **Powerful like math** - Functional constructs that compose elegantly
3. **Helpful like a mentor** - Clear errors that teach, not punish

## Quick Start

```compi
-- Your first program
say "Hello, World!"

-- Variables are immutable by default
let name = "Alice"
let age = 25

-- Functions use arrows (natural flow)
let greet = name -> "Hello, " ++ name ++ "!"

-- Call functions naturally
say (greet "Bob")

-- Pattern matching is intuitive
let describe = x -> match x
  | 0       -> "zero"
  | 1       -> "one"
  | n if n < 0 -> "negative"
  | _       -> "many"
```

## Unique Features

### 1. The `say` keyword
Instead of cryptic `print` or `console.log`, we use `say` - because that's what you're doing!

```compi
say "Hello!"           -- prints: Hello!
say 42                 -- prints: 42
say [1, 2, 3]          -- prints: [1, 2, 3]
```

### 2. The `ask` keyword
Get input naturally:

```compi
let name = ask "What's your name? "
say ("Nice to meet you, " ++ name)
```

### 3. Pipeline operator `|>`
Chain operations left-to-right (how you read!):

```compi
[1, 2, 3, 4, 5]
  |> filter (x -> x > 2)
  |> map (x -> x * x)
  |> sum
  |> say    -- prints: 50
```

### 4. Friendly keywords
- `and` instead of `&&`
- `or` instead of `||`
- `not` instead of `!`
- `is` for equality (or `==`)
- `isnt` for inequality (or `!=`)

```compi
if x > 0 and x < 10 then
  say "single digit positive"
```

### 5. Optional semicolons and parentheses
Write clean code:

```compi
-- Both work:
let result = add(1, 2)
let result = add 1 2
```

## Types

### Primitive Types
```compi
Int      -- 64-bit signed integer: 42, -17, 1_000_000
Float    -- 64-bit floating point: 3.14, -0.5, 1e10
Bool     -- true, false
Char     -- 'a', '\n', '\u{1F600}'
String   -- "hello", "multi\nline"
Unit     -- () - the empty type
```

### Compound Types
```compi
-- Lists (homogeneous)
let nums: [Int] = [1, 2, 3]

-- Tuples (heterogeneous, fixed size)
let person: (String, Int) = ("Alice", 30)

-- Records (named fields)
let user = { name: "Bob", age: 25 }

-- Options (nullable done right)
let maybe: Option[Int] = Some 42
let nothing: Option[Int] = None

-- Results (errors done right)
let ok: Result[Int, String] = Ok 42
let err: Result[Int, String] = Err "something went wrong"
```

### Custom Types (Algebraic Data Types)
```compi
-- Sum types (enums with data)
type Shape =
  | Circle Float           -- radius
  | Rectangle Float Float  -- width, height
  | Triangle Float Float Float  -- three sides

-- Use with pattern matching
let area = shape -> match shape
  | Circle r -> 3.14159 * r * r
  | Rectangle w h -> w * h
  | Triangle a b c ->
      let s = (a + b + c) / 2.0
      sqrt (s * (s - a) * (s - b) * (s - c))

-- Product types (records)
type Person = {
  name: String,
  age: Int,
  email: Option[String]
}

-- Generic types
type Tree[a] =
  | Leaf a
  | Branch (Tree[a]) (Tree[a])
```

## Functions

### Basic Functions
```compi
-- Single parameter
let double = x -> x * 2

-- Multiple parameters (curried by default)
let add = x -> y -> x + y

-- Or use tuple for uncurried
let add_tuple = (x, y) -> x + y

-- Explicit type annotations
let greet: String -> String = name -> "Hello, " ++ name
```

### Named Functions (for recursion)
```compi
-- Use 'fun' for recursive functions
fun factorial n =
  if n <= 1 then 1
  else n * factorial (n - 1)

-- Or pattern matching style
fun fib n = match n
  | 0 -> 0
  | 1 -> 1
  | n -> fib (n - 1) + fib (n - 2)
```

### Higher-Order Functions
```compi
let apply_twice = f -> x -> f (f x)
let result = apply_twice (x -> x + 1) 5  -- 7

-- Partial application is natural
let add = x -> y -> x + y
let add5 = add 5
say (add5 10)  -- 15
```

## Control Flow

### If Expressions
```compi
-- Everything is an expression!
let max = a -> b -> if a > b then a else b

-- Multi-branch
let grade = score ->
  if score >= 90 then "A"
  else if score >= 80 then "B"
  else if score >= 70 then "C"
  else "F"
```

### Pattern Matching
```compi
-- The match expression
let describe = x -> match x
  | 0 -> "zero"
  | 1 -> "one"
  | n if n < 0 -> "negative"
  | n if n > 100 -> "big"
  | _ -> "something else"

-- Destructuring
let first = list -> match list
  | [] -> None
  | [x, ..rest] -> Some x

-- Record patterns
let get_name = person -> match person
  | { name, age } if age >= 18 -> name
  | { name, .. } -> name ++ " (minor)"

-- Nested patterns
let deep_match = x -> match x
  | Some (Ok value) -> value
  | Some (Err msg) -> panic msg
  | None -> 0
```

### Let Bindings
```compi
-- Simple binding
let x = 42

-- Pattern binding
let (a, b) = (1, 2)
let { name, age } = person

-- Let-in expression (scoped)
let result =
  let x = 10
  let y = 20
  x + y  -- 30
```

## Lists and Collections

### List Operations
```compi
let nums = [1, 2, 3, 4, 5]

-- Indexing (zero-based)
let first = nums[0]      -- 1
let last = nums[-1]      -- 5 (negative indexing!)

-- Slicing
let middle = nums[1..4]  -- [2, 3, 4]
let tail = nums[1..]     -- [2, 3, 4, 5]

-- Cons operator
let more = 0 :: nums     -- [0, 1, 2, 3, 4, 5]

-- Concatenation
let all = [1, 2] ++ [3, 4]  -- [1, 2, 3, 4]

-- List comprehensions
let squares = [x * x | x <- nums, x > 2]  -- [9, 16, 25]
```

### Standard Functions
```compi
-- Map: transform each element
map (x -> x * 2) [1, 2, 3]  -- [2, 4, 6]

-- Filter: keep matching elements
filter (x -> x > 2) [1, 2, 3, 4]  -- [3, 4]

-- Fold: reduce to single value
fold (+) 0 [1, 2, 3, 4]  -- 10

-- And many more...
length, reverse, sort, zip, take, drop, head, tail,
any, all, find, partition, group_by, flatten, ...
```

## Error Handling

### Option Type
```compi
-- Represent missing values
let find_user = id ->
  if id == 1 then Some { name: "Alice" }
  else None

-- Handle with pattern matching
match find_user 1
  | Some user -> say user.name
  | None -> say "Not found"

-- Or use combinators
find_user 1
  |> map (u -> u.name)
  |> unwrap_or "Unknown"
  |> say
```

### Result Type
```compi
-- Represent operations that can fail
let divide = (a, b) ->
  if b == 0 then Err "division by zero"
  else Ok (a / b)

-- Handle errors
match divide (10, 2)
  | Ok result -> say result
  | Err msg -> say ("Error: " ++ msg)

-- Chain fallible operations
let safe_math = x ->
  divide (100, x)
    |> and_then (y -> divide (y, 2))
    |> map (z -> z + 1)
```

### Panic (for unrecoverable errors)
```compi
-- Last resort!
let must_be_positive = n ->
  if n <= 0 then panic "expected positive number"
  else n
```

## Modules and Imports

```compi
-- File: math.compi
module Math

export let pi = 3.14159
export let e = 2.71828

export fun square x = x * x
export fun cube x = x * x * x

-- Private (not exported)
let helper = x -> x + 1


-- File: main.compi
import Math              -- import all
import Math (pi, square) -- import specific
import Math as M         -- import with alias

say Math.pi
say (M.square 5)
```

## Comments

```compi
-- Single line comment

{-
   Multi-line
   comment
-}

--- Documentation comment (for generating docs)
--- Calculates the factorial of n
fun factorial n = ...
```

## Operators

### Arithmetic
```compi
+   -- addition
-   -- subtraction
*   -- multiplication
/   -- division (integer division for Int)
//  -- floor division
%   -- modulo
**  -- power
```

### Comparison
```compi
==  or is     -- equality
!=  or isnt   -- inequality
<   -- less than
>   -- greater than
<=  -- less or equal
>=  -- greater or equal
```

### Logical
```compi
and  or &&   -- logical and
or   or ||   -- logical or
not  or !    -- logical not
```

### Other
```compi
++   -- string/list concatenation
::   -- cons (prepend to list)
|>   -- pipeline
<|   -- reverse pipeline
>>   -- function composition (left to right)
<<   -- function composition (right to left)
..   -- range (exclusive end)
..=  -- range (inclusive end)
```

## Type Inference

Types are inferred but can be annotated:

```compi
-- Inferred as Int
let x = 42

-- Inferred as String -> String
let greet = name -> "Hello, " ++ name

-- Explicit annotation when needed
let parse: String -> Option[Int] = s -> ...

-- Generic functions
let identity: a -> a = x -> x
let first: (a, b) -> a = (x, y) -> x
```

## Examples

### FizzBuzz
```compi
fun fizzbuzz n =
  let divisible_by = d -> n % d == 0
  if divisible_by 15 then "FizzBuzz"
  else if divisible_by 3 then "Fizz"
  else if divisible_by 5 then "Buzz"
  else to_string n

[1..=100] |> map fizzbuzz |> each say
```

### Quicksort
```compi
fun quicksort list = match list
  | [] -> []
  | [pivot, ..rest] ->
      let smaller = filter (x -> x < pivot) rest
      let larger = filter (x -> x >= pivot) rest
      quicksort smaller ++ [pivot] ++ quicksort larger
```

### Binary Tree
```compi
type Tree[a] =
  | Empty
  | Node a (Tree[a]) (Tree[a])

fun insert tree value = match tree
  | Empty -> Node value Empty Empty
  | Node v left right ->
      if value < v then Node v (insert left value) right
      else Node v left (insert right value)

fun inorder tree = match tree
  | Empty -> []
  | Node v left right -> inorder left ++ [v] ++ inorder right

-- Usage
let tree = [5, 3, 7, 1, 4]
  |> fold insert Empty

inorder tree |> say  -- [1, 3, 4, 5, 7]
```

### HTTP Server (future stdlib)
```compi
import Http

let handler = request -> match request.path
  | "/" -> Http.ok "Welcome!"
  | "/api/users" -> Http.json (get_users ())
  | _ -> Http.not_found "Page not found"

Http.serve 8080 handler
```
