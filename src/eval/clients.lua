clients = {}

for _, c in ipairs(client.get()) do
	local tags = {}
	for _, t in ipairs(c:tags()) do
		table.insert(tags, t.name)
	end

	table.insert(clients, {
		name = c.name,
		class = c.class,
		pid = c.pid,
		screen = c.screen.index,
		tags = tags,
	})
end

return require("modules.json").encode(clients)
