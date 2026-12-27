import { afterEach, expect, test } from "bun:test";
import { cleanup, render } from "@testing-library/react";
import { FormError } from "./Form";

afterEach(cleanup);

const refused = (message: string, submittedAt: number) => ({
  error: { message, fields: {} },
  submittedAt,
});

test("of two refused actions, the message is of the last one", () => {
  const redeem = refused("The coupon is used up.", 1);
  const disable = refused("Only an admin can do this.", 2);
  const { getByRole } = render(<FormError of={[redeem, disable]} />);
  expect(getByRole("alert").textContent).toBe("Only an admin can do this.");
});

test("an old refusal goes away when the next action works", () => {
  const works = { error: null, submittedAt: 2 };
  const { queryByRole } = render(<FormError of={[refused("Used up.", 1), works]} />);
  expect(queryByRole("alert")).toBeNull();
});
