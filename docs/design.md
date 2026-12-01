# Language Design

Ouro is a statically typed language with Python-like readability.&#x20;

I think I want it to use the rust compiler - if possible we can get the speed / safety of rust. The extensibility of lisp like languages (using racket as the example of letting us define new keywords), the conciseness ( perhaps some syntax too) and elegance ml based languages (love ocaml), and crucially the readability of python.

Notes:

- keyword names are placeholders for now.

- How are we going to do syntax highlighting?

- How can we make it clear what is language keywords vs custom keywords?

## Design Qualities

- **First-class data types.** A `record` defines a named type with declared fields, typed construction, value equality, and immutable values. Records can have computed properties and methods. Libraries can derive codecs and schemas from their field definitions.

- **Explicit state.** An invoice stores data. An invoice posting rule receives an invoice on each call. A service that holds a connection pool declares that state explicitly.

- **Discoverable extension contracts.** A platform author defines the required hooks, their types, and the helpers available to implementations. A stateless implementation can have a name without needing a record or an instance. The working names are `contract` for the extension point and `module ... implements` for an implementation.

- **Library-defined declarations.** A library can introduce forms such as `posting` and `action`. A macro can turn one declaration into a typed implementation, an adapter, and metadata. Compiler diagnostics should point to the source declaration, and editor navigation should lead to the extension contract.

- **Catalogs as platform APIs.** A catalog lets the platform collect, look up, iterate over, and dispatch to implementations. The app builds each catalog explicitly, and importing a module never registers anything. An action can be called directly with typed arguments or invoked by a generic endpoint that selects the action by name and decodes the payload against its input type.

- **Shared behavior with clear ownership.** A posting rule supplies `lookup_key` and `entries`. The ledger platform supplies `diff`. Contracts can provide defaults where customization is intended, while the engine owns behavior that must apply to every implementation.

## Concurrency Priorities

- **v1.** Support `async` functions and `await` for asynchronous I/O. Ouro's runtime drives them, with no separate host program.

- **Nice to have.** Multicore execution of Ouro code and a native concurrency model inspired by Go’s lightweight tasks and Elixir’s isolation and supervision.

## Syntax Priorities

- **After v1.** Let libraries export declaration keywords such as `posting` and `action`. Ouro defines the fixed grammar for headers and bodies. The imported library defines the declaration’s contract and what it expands into.

- **v1 (milestone 3).** A compiler-defined `posting` form can prove the ledger example end to end before libraries can define their own forms.

## Python Ledger Example

This is the Python baseline for the platform and domain split. A posting rule declares the entries a source record should contribute. The ledger compares those entries with what it has already recorded.

### Platform Contract

```python
from abc import ABC, abstractmethod

type LookupKey = tuple[str, str]


class BasePosting[Source](ABC):
    @classmethod
    @abstractmethod
    def lookup_key(cls, source: Source) -> LookupKey:
        """Identify this rule's prior postings for the source."""
        ...

    @classmethod
    @abstractmethod
    def entries(cls, source: Source, postings: PostingFactory) -> list[Posting]:
        """Return the complete set of desired postings for the source."""
        ...

    @classmethod
    def diff(
        cls,
        source: Source,
        ledger: LedgerReader,
        postings: PostingFactory,
    ) -> PostingDiff:
        prior = ledger.effective_entries_for(cls.lookup_key(source))
        desired = cls.entries(source, postings)
        return diff_entries(prior=prior, desired=desired)
```

### Domain Rule

```python
@posting_rules.register(Invoice)
class InvoiceRecognition(BasePosting[Invoice]):
    @classmethod
    def lookup_key(cls, invoice: Invoice) -> LookupKey:
        return ("invoice_recognition", str(invoice.id))

    @classmethod
    def entries(cls, invoice: Invoice, postings: PostingFactory) -> list[Posting]:
        if invoice.approved_on is None:
            return []

        return [
            postings.entry(
                effective_date=invoice.approved_on,
                debit=Account.SUPPLIES_EXPENSE,
                credit=Account.ACCOUNTS_PAYABLE,
                cents=invoice.total_cents,
            )
        ]
```

The registry decorator checks that the class implements the required hooks and registers it for `Invoice`. The engine can iterate through the rules for that source type and call each rule's inherited `diff`. Every call receives the invoice and a posting factory, so the rule class needs no instance state.

If an invoice was posted for $100 and corrected to $120, `entries` returns the full $120 posting. `diff` computes the $20 change. The engine applies the closed-period policy when it commits the adjustment.

The ABC makes the extension contract discoverable, and the decorator puts registration next to the implementation. A library-defined `posting` declaration could express both and use the source type once.

## Action Example

```text
action ApproveOrder(input: ApproveOrderInput) -> ApprovedOrder:
    return orders.approve(input.order_id)
```

The domain author writes the operation. The action library defines the contract and generates the dispatch adapter and metadata. The platform can invoke the action by name from a single endpoint, list it in a catalog, or expose its input schema. Application code can also call the typed function directly.
