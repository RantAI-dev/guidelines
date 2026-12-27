import { Button, FormActions, Screen, TextField } from "../ui";

/** Signs in with an access token. Replace it when the product has its own accounts. */
export function SignIn({ onSignIn }: { onSignIn: (token: string) => void }) {
  return (
    <Screen title="Sign in">
      <form
        className="grid max-w-md gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          const token = String(new FormData(event.currentTarget).get("token")).trim();
          if (token !== "") onSignIn(token);
        }}
      >
        <TextField label="Access token" name="token" type="password" />
        <FormActions>
          <Button type="submit" look="primary">
            Sign in
          </Button>
        </FormActions>
      </form>
    </Screen>
  );
}
