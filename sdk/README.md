# FireCraft Lightweight SDK

Zero-dependency clients for automating FireCraft over its embedded `firecraft mcp` JSON-RPC 2.0 server and CLI `apply` command catalog.

## Python (`sdk/python/firecraft_sdk.py`)

```python
from firecraft_sdk import FireCraftClient

with FireCraftClient("firecraft") as fc:
    fc.apply("document.demoShowcase")
    fc.apply("align.centerCanvas")
    fc.apply("commands.repeatLast")
    print(fc.info())
    fc.export("out.png")
```

## Node.js (`sdk/js/firecraft.mjs`)

```js
import { FireCraftClient } from "./js/firecraft.mjs";

const fc = new FireCraftClient("firecraft");
await fc.connect();
await fc.apply("document.demoShowcase");
await fc.apply("align.centerCanvas");
await fc.export("out.png");
fc.close();
```
