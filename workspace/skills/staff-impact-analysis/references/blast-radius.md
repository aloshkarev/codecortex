# Blast Radius Mapping

When a core component changes, the impact ripples through the system. Identifying the blast radius is the most critical step in impact analysis.

## 1. Direct vs. Transitive Dependencies
- **Direct:** Files or modules that explicitly import and invoke the modified code.
- **Transitive:** Code that depends on the direct consumers. For example, if you change a database model, the repository is directly affected, but the business logic using the repository, and the API endpoints serving the business logic, and the UI consuming the API are all transitively affected.

## 2. Tooling and Strategies
- **Code Graph Tools (`codecortex`):** Use graph-based context tools to query relationships. Map incoming edges (who depends on this) with `cortex` graph and impact queries.
- **Global Search (`rg` / `grep`):** Search for exact symbol names, module paths, or API routes.
- **Type Systems:** In strongly typed languages, renaming a field or changing a signature will cause compile errors, which is a highly effective way to map the blast radius.

## 3. Hidden Boundaries
Be exceptionally vigilant about boundaries that hide dependencies from compilers and linters:
- **API Boundaries:** Frontend applications or external services calling REST/GraphQL endpoints.
- **Message Queues:** Event-driven architectures (Kafka, RabbitMQ, SQS) where consumers of an event expect a specific payload schema.
- **Database/Storage:** Analytics jobs, ETL pipelines, or reporting tools reading directly from the database.
- **Dynamic Access:** Reflection, dependency injection by string name, or dynamic serialization/deserialization.