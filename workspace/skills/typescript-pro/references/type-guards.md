# TypeScript Type Guards & Narrowing

Robust TypeScript code avoids `as` assertions. Instead, it proves types to the compiler using control flow analysis.

## 1. Discriminated Unions
The most powerful pattern in TypeScript for state machines and Redux-like actions. Ensure all variants share a common literal field (the discriminant).

```typescript
type NetworkState = 
  | { status: 'loading' }
  | { status: 'success', data: string }
  | { status: 'error', code: number };

function handleResponse(state: NetworkState) {
  if (state.status === 'success') {
    // TS knows 'data' exists here
    console.log(state.data);
  }
}
```

## 2. Exhaustiveness Checking (The `never` trick)
When using discriminated unions in a `switch` statement, enforce that all cases are handled by assigning to `never`.
```typescript
function assertNever(x: never): never {
  throw new Error(`Unhandled case: ${x}`);
}

switch (state.status) {
  case 'loading': break;
  case 'success': break;
  case 'error': break;
  default:
    // If a new status is added to NetworkState, this line throws a compile error!
    assertNever(state);
}
```

## 3. Custom Type Predicates (`is`)
When extracting narrowing logic into a separate function, you must use a type predicate to inform the compiler.
```typescript
function isStringArray(arr: any[]): arr is string[] {
  return arr.every(item => typeof item === 'string');
}

if (isStringArray(myArray)) {
  // TS knows myArray is string[]
}
```

## 4. Assertion Functions (`asserts`)
Use assertion functions for validation that throws if the condition is not met. After the function call, TS narrows the type for the rest of the scope.
```typescript
function assertIsUser(obj: any): asserts obj is User {
  if (!obj || typeof obj.id !== 'string') {
    throw new Error("Not a user");
  }
}

function process(data: any) {
  assertIsUser(data);
  // data is now strongly typed as User
  console.log(data.id);
}
```

## 5. Avoid `as` (Type Assertions)
- **BAD:** `const user = data as User;` (Lies to the compiler, hides runtime crashes).
- **GOOD:** Use Zod, Valibot, or custom type predicates to parse unknown data at runtime.