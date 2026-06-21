# React 19 Features & Patterns

React 19 introduces major paradigm shifts in how data is fetched, state is managed, and forms are handled.

## 1. The `use()` Hook
The `use()` hook allows reading the value of a Promise or Context during render. Unlike standard hooks, `use()` can be called conditionally.
- When passing a Promise, it integrates directly with `<Suspense>` boundaries.
- **Rule:** Do *not* create the Promise inside the render function on every render. Pass it down from a Server Component, a cache, or a data fetching library.

## 2. Actions and `useActionState`
React 19 makes mutations first-class citizens. You can now pass async functions directly to the `action` prop of a `<form>`.

```tsx
import { useActionState } from "react";

async function updateProfile(prevState: State, formData: FormData) {
  // perform mutation
  return { success: true };
}

export function ProfileForm() {
  // Replaces the experimental useFormState
  const [state, formAction, isPending] = useActionState(updateProfile, null);

  return (
    <form action={formAction}>
      <input name="username" />
      <button disabled={isPending}>Submit</button>
      {state?.success && <p>Updated!</p>}
    </form>
  );
}
```

## 3. `useFormStatus` and `useOptimistic`
- `useFormStatus`: Reads the pending state of the parent `<form>`. Must be used inside a child component of the form.
- `useOptimistic`: Allows you to display the expected outcome of an action immediately while the background mutation is still pending.

## 4. Document Metadata
React 19 natively supports rendering `<title>`, `<meta>`, and `<link>` tags directly inside components. You no longer need libraries like `react-helmet`. React will automatically hoist these elements to the `<head>`.

```tsx
function BlogPost({ post }) {
  return (
    <article>
      <title>{post.title}</title>
      <meta name="description" content={post.summary} />
      <h1>{post.title}</h1>
    </article>
  );
}
```