# Advanced TypeScript Types

TypeScript 5.0+ provides a Turing-complete type system. Use it to encode business logic and constraints directly into the compiler.

## 1. Conditional Types
Use conditional types to extract or transform types based on input.
```typescript
type ExtractId<T> = T extends { id: infer U } ? U : never;
// ExtractId<{ id: string, name: string }> resolves to string
```

## 2. Mapped Types & Key Remapping
Transform existing types by iterating over their keys. Use `as` to rename keys during mapping.
```typescript
type Getters<T> = {
  [K in keyof T as `get${Capitalize<string & K>}`]: () => T[K]
};
// Converts { name: string } to { getName: () => string }
```

## 3. Template Literal Types
Encode string patterns directly into the type system to enforce strict API paths or event names.
```typescript
type HTTPMethod = 'GET' | 'POST';
type Route = `/${string}`;
type Endpoint = `${HTTPMethod} ${Route}`;

const valid: Endpoint = "GET /users"; // OK
const invalid: Endpoint = "FETCH users"; // Error
```

## 4. The `satisfies` Operator
Use `satisfies` to validate an object matches a type *without* widening its inferred type (unlike `: Type` annotation).
```typescript
type Config = Record<string, string | number>;

// 'const' retains the exact literal types, 'satisfies' checks it against Config
const myConfig = {
  port: 8080,
  host: "localhost"
} satisfies Config;

// myConfig.port is strictly known as a number, not string | number
```

## 5. Branded Types (Nominal Typing)
TypeScript uses structural typing, meaning any string can be passed to a function expecting a string. Branded types fake nominal typing to prevent mixing up different IDs (e.g., passing a UserID to a function expecting a PostID).
```typescript
type Brand<K, T> = K & { __brand: T };
type UserId = Brand<string, 'UserId'>;
type PostId = Brand<string, 'PostId'>;

const getPost = (id: PostId) => { ... }
```