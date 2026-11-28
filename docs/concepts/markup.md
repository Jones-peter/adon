# Markup (`.adon`)

A `.adon` file is clean, XML-like markup that describes screen or component
structure—and nothing else.

```xml
<Screen title='Orders'>
  <Column class='page'>
    <SearchField id='search' placeholder='Filter orders...' on_change='search' />
    <List id='orders' items='{visible}' item='OrderCard' on_refresh='load'>
      <empty>
        <EmptyState title='No orders yet' subtitle='New orders will appear here.' />
      </empty>
    </List>
  </Column>
</Screen>
```

## Bindings (`{expr}`)

Curly braces read reactive attributes or simple expressions from the paired
Python screen or component props:

- Text interpolation: `<Text>Hello, {user.name}</Text>`
- Whole-value property binding: `items='{visible}'`, `loading='{save.running}'`
- Mixed attribute strings: `class='badge {tone}'`

!!! warning "Bindings are never executed with Python `eval`"
    `adon-compiler` parses bindings using a restricted expression grammar
    (names, attribute chains, simple boolean/comparison expressions). Complex
    formatting or filtering belongs in a `@computed` property in Python.

## Built-in structural directives

Directives use lowercase tags so they stand apart visually from PascalCase UI
components:

| Tag | Purpose |
| --- | --- |
| `<if when='{cond}'>` and `<else>` | Conditional rendering |
| `<for each='{items}' as='item' key='id'>` | Keyed repeated layout (small lists) |
| `<List items='{items}' item='RowCard'>` | High-performance virtualized scrolling list |
| `<slot>` | Child insertion point inside reusable `<Component>` definitions |
| `<empty>` | Empty-state placeholder inside `<List>` |
| `<Await resource='{data}'>` | Declarative loading, error, and ready states for async resources |

## Reusable components & package prefixes

Components without logic require only a `.adon` file in `components/`:

```xml
<Component name='OrderCard' props='order: Order, on_tap: callable = none'>
  <Card class='order-card' on_tap='on_tap'>
    <Text class='title'>{order.customer}</Text>
    <Text class='muted'>{order.total}</Text>
  </Card>
</Component>
```

Components installed via packages use their package prefix to prevent tag
collisions:

```xml
<kit:Calendar selected='{date}' on_select='pick_date' />
```

## Diagnostics designed for humans and AI

Every compiler error carries file, line, column, human explanation, and an
actionable suggestion:

```text
screens/login.adon: error at 4:5: `Buton` is not a known component
  help: did you mean `Button`?
```

`<script>` and `<style>` tags are rejected explicitly with pointers to the
paired `.py` or CSS file.
