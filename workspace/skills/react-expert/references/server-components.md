# React Server Components (RSC)

Server Components execute exclusively on the server, resulting in zero bundle size added to the client and allowing direct access to backend resources.

## 1. The Default is Server
In an RSC-enabled framework (like Next.js App Router), all components are Server Components by default.
- **Can:** Fetch data directly from a database, read file systems, use server-side secrets.
- **Cannot:** Use state (`useState`), effects (`useEffect`), or browser APIs (`window`, event listeners).

## 2. The `"use client"` Directive
To use client-side interactivity, you must explicitly opt-in by placing `"use client"` at the very top of the file.
- This creates a boundary. All components imported by a Client Component automatically become Client Components.
- **Rule of Thumb:** Push the `"use client"` directive as far down the component tree as possible (e.g., make the `Toggle` button a Client Component, but keep the `Sidebar` layout a Server Component).

## 3. The Interleaving Pattern (Passing Server Components as Props)
A Client Component cannot directly import a Server Component. However, a Server Component can pass another Server Component to a Client Component as `children` or a prop.

```tsx
// ServerComponent.tsx
import ClientLayout from './ClientLayout';
import HeavyServerWidget from './HeavyServerWidget';

export default function Page() {
  return (
    <ClientLayout>
      {/* HeavyServerWidget runs on the server, its output is passed as children */}
      <HeavyServerWidget />
    </ClientLayout>
  );
}
```

## 4. Data Fetching
Server Components should use standard `async/await` for data fetching.
```tsx
export default async function UserProfile({ userId }) {
  const user = await db.user.findUnique(userId);
  return <div>{user.name}</div>;
}
```
If multiple independent fetches are needed, do not block sequentially. Fetch them concurrently using `Promise.all` or wrap them in separate `<Suspense>` boundaries.