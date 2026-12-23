# Real MCP server

Lets Claude see and build in the project you have open in Real. It runs on your own Cloudflare account.

```
Claude  ->  your Worker (/mcp/<key>)  <-  Real, on your computer
```

Real connects out to the Worker, so nothing on your computer is opened to the internet.

## Set it up

You need a free [Cloudflare](https://dash.cloudflare.com/sign-up) account. This works from a phone, and adds the bindings for you:

1. In the Cloudflare dashboard, open **Workers & Pages**, choose **Create**, then import a repository from GitHub.
2. Pick this repository. Keep the name `real-mcp` and leave the build settings as they are. The deploy command should be `npx wrangler deploy`.
3. Deploy. Later pushes to `main` update it.

Pasting the code into the dashboard editor doesn't work, because that leaves out the bindings.

From a computer with [Node.js](https://nodejs.org) 22 or newer, you can use `cd mcp && npm install && npx wrangler login && npm run deploy` instead.

Either way you get an address like `real-mcp.yourname.workers.dev`. Opening it should say that the server is running. Then:

1. In Real, choose **View > Connect Claude**, paste that address and press **Connect**.
2. Press **Copy link**.
3. In Claude, open **Settings > Connectors**, add a custom connector and paste the link.

With Claude Code: `claude mcp add --transport http real <link>`

Then ask for something, such as "build a small house in Real and check how it looks".

## Tools

| Tool | What it does |
|---|---|
| `get_scene` | Lists the objects with their position, size, color and modifiers |
| `build` | Models meshes, outlines, turned shapes, pipes and text; extrudes, moves, colors, cuts, copies and deletes. One call is one undo |
| `screenshot` | Takes a picture of the 3D view |
| `undo` | Undoes the last change |

Claude can't open, save or export files on your computer through this.

## Keep the link private

The link contains a random key, and anyone who has it can see and change your open project while Real is connected. If it gets out, press **Make a new link** in Real and update the connector.

## Work on it

`npm run dev` runs it at `localhost:8787`, which Real also accepts as an address. `npm test` checks the protocol, and `npm run check` checks the types.
