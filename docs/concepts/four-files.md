# The four files

An adon project is organized around strictly **four file kinds**, analogous to
Android Studio separating XML layouts from Kotlin/Java logic:

| File | Job | Android Studio analogy |
| --- | --- | --- |
| `.adon` | UI tree structure & bindings | XML layout |
| `.py` | Screens, `@store` shared state, `@action` handlers | Kotlin / Java classes |
| `.adon.css` | Visual tokens, styles, states, theme/platform rules | `styles.xml` / themes |
| `adon.toml` | App metadata, targets, packages, permissions, network rules | `AndroidManifest.xml` + Gradle |

## Strict separation rules

1. **Markup holds zero logic.** `<script>` and `<style>` blocks inside `.adon`
   files are hard compiler errors.
2. **Python holds zero UI layout.** Screens never instantiate or nest UI widgets
   imperatively in Python code.
3. **`.adon.css` holds zero behaviour.** Styles control tokens, appearance, and
   motion parameters only.
4. **Screens pair by filename.** `screens/login.adon` pairs automatically with
   `screens/login.py` (`class Login(Screen)`). Purely visual components in
   `components/` only need a `.adon` file unless they own behaviour.

## How markup connects to Python

| In `.adon` markup | In paired `.py` screen |
| --- | --- |
| `id='email'` | `self.ui.email` (typed via compiler-generated `.pyi` stub) |
| `on_tap='sign_in'` | Calls `self.sign_in()` `@action` method on tap |
| `{error}` | Subscribes to `self.error` reactive state and updates automatically |
| `<Link to='/forgot'>` | Declarative navigation requiring zero Python glue |

### Complete paired example

=== "screens/login.adon"

    ```xml
    <Screen title='Sign in'>
      <Column class='page'>
        <TextField id='email' label='Email' keyboard='email' />
        <PasswordField id='password' label='Password' />
        <Text class='error' visible='{error}'>{error}</Text>
        <Button id='sign_in' kind='primary' loading='{sign_in.running}' on_tap='sign_in'>
          Sign in
        </Button>
        <Link to='/forgot'>Forgot password?</Link>
      </Column>
    </Screen>
    ```

=== "screens/login.py"

    ```python
    from adon import Screen, action, state
    from adon.auth import auth

    class Login(Screen):
        error = state('')

        @action(once=True)
        async def sign_in(self) -> None:
            try:
                await auth.sign_in(
                    email=self.ui.email.text,
                    password=self.ui.password.text,
                )
                self.go('/')
            except auth.Error as exc:
                self.error = str(exc)
    ```

=== "screens/login.adon.css"

    ```css
    .page {
      padding: 20;
      gap: 12;
    }

    .error {
      color: $danger;
    }
    ```

Notice how `loading='{sign_in.running}'` automatically binds the button's
loading spinner to the `@action`'s reactive `.running` property without manual
boolean boilerplate.

## Further reading

- [Markup (.adon)](markup.md)
- [Styling (.adon.css)](styling.md)
- [Routing](routing.md)
- [adon.toml reference](../reference/adon-toml.md)
