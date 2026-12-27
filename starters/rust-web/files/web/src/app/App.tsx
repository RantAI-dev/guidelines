import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { Navigate, NavLink, Route, Routes } from "react-router";
import { session } from "../contracts/session";
import { Button } from "../ui";
import { features } from "./features";
import { SignIn } from "./SignIn";

export function App() {
  const client = useQueryClient();
  const [isSignedIn, setIsSignedIn] = useState(session.token() !== null);

  function signIn(token: string) {
    session.start(token);
    setIsSignedIn(true);
  }

  function signOut() {
    session.end();
    client.clear();
    setIsSignedIn(false);
  }

  if (!isSignedIn) return <SignIn onSignIn={signIn} />;
  return (
    <div className="flex min-h-dvh flex-col md:flex-row">
      <nav className="flex items-center gap-1 border-line border-b p-3 md:w-56 md:flex-col md:items-stretch md:border-r md:border-b-0 md:p-4">
        {features.map(({ path, label }) => (
          <NavLink
            key={path}
            to={path}
            className="rounded-md px-3 py-2 text-muted text-sm hover:bg-sunken aria-[current=page]:bg-sunken aria-[current=page]:font-medium aria-[current=page]:text-ink"
          >
            {label}
          </NavLink>
        ))}
        <div className="ml-auto md:mt-auto md:ml-0">
          <Button onClick={signOut}>Sign out</Button>
        </div>
      </nav>
      <Routes>
        {features.map(({ path, Page }) => (
          <Route key={path} path={path} element={<Page />} />
        ))}
        <Route path="*" element={<Navigate to={features[0].path} replace />} />
      </Routes>
    </div>
  );
}
