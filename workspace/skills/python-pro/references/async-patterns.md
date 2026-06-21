# Async Patterns in Python

Writing efficient asynchronous Python using `asyncio` requires understanding the event loop, avoiding blocking calls, and properly managing concurrency.

## 1. The Golden Rule of Async
**Never block the event loop.** If you must perform a blocking CPU-bound or legacy I/O-bound operation, offload it using `asyncio.to_thread()` or an executor.
```python
import asyncio
import time

def blocking_io():
    time.sleep(1) # Legacy blocking code

async def main():
    # Correctly offloads blocking I/O to a thread
    await asyncio.to_thread(blocking_io)
```

## 2. Task Groups (Python 3.11+)
Use `asyncio.TaskGroup` instead of `asyncio.gather` for managing multiple concurrent tasks. TaskGroups provide better error handling and context management.
```python
import asyncio

async def fetch_data(id: int) -> dict: ...

async def fetch_all():
    async with asyncio.TaskGroup() as tg:
        task1 = tg.create_task(fetch_data(1))
        task2 = tg.create_task(fetch_data(2))
    
    # Execution blocks until both tasks are complete.
    # If one task fails, the other is cancelled automatically.
    return task1.result(), task2.result()
```

## 3. Concurrency Limiting (Semaphores)
When hitting external APIs, prevent overwhelming the service (or running out of file descriptors) by using `asyncio.Semaphore`.
```python
import asyncio

sem = asyncio.Semaphore(10) # Max 10 concurrent requests

async def bounded_fetch(url: str):
    async with sem:
        return await fetch(url)
```

## 4. Async Context Managers and Iterators
- Implement `__aenter__` and `__aexit__` for async resource management (e.g., DB connections).
- Implement `__aiter__` and `__anext__` for streaming large datasets asynchronously without holding everything in memory.