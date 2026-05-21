clients = {}

for s in screen do
	for _, c in ipairs(s.clients) do
		local tags = {}
		for _, t in ipairs(c:tags()) do
			table.insert(tags, t.name)
		end

		table.insert(clients, {
			name = c.name,
			class = c.class,
			pid = c.pid,
			screen = s.index,
			tags = tags,
		})
	end
end

return require("modules.json").encode(clients)
