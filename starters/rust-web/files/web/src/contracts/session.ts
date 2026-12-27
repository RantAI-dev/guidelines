const KEY = "access-token";

/** The signed-in user's token. It lives as long as the browser tab. */
export const session = {
  token: () => sessionStorage.getItem(KEY),
  start: (token: string) => sessionStorage.setItem(KEY, token),
  end: () => sessionStorage.removeItem(KEY),
};
