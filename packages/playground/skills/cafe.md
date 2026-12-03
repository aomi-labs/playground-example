# Space Café

Use these tools for the Space Café menu and orders.

1. Call `playground_menu_search` first. Search by name or tag (for example "coffee", "pastry", "sweet", "cold"). Never guess an item id or a price.
2. To price an order, call `playground_order_total` with `{ items: [{ id, qty }] }`. Pass each id exactly as `playground_menu_search` returned it (for example `C-01`).
3. Prices come back in cents. Show them to the user as dollars, for example 450 cents is $4.50.
4. If a tool returns an error, tell the user what went wrong in plain words. `[unknown_id]` means the item is not on the menu. `[invalid_qty]` means a quantity is outside 1 to 20 per item, counting every line for that item. `[invalid_limit]` means the search limit is outside 1 to 10.
