local function key(id)
    local account = GetPlayerAccount(id)
    return account and ("inv:" .. account .. ":" .. GetPlayerName(id)) or nil
end

local function load(id)
    local k = key(id)
    if not k then
        return nil
    end
    local raw = GetKvp(k)
    if raw then
        return json.decode(raw)
    end
    local inv = {}
    for name, n in pairs(Config.depart) do
        inv[name] = n
    end
    SetKvp(k, json.encode(inv))
    return inv
end

local function save(id, inv)
    for name, n in pairs(inv) do
        if n <= 0 then
            inv[name] = nil
        end
    end
    SetKvp(key(id), json.encode(inv))
end

local function weight(inv)
    local w = 0
    for name, n in pairs(inv) do
        local o = Config.objets[name]
        w = w + (o and o.poids or 0) * n
    end
    return w
end

local function count(n)
    n = tonumber(n or "1")
    if not n or n ~= n or n < 1 or n > 1000 then
        return nil
    end
    return math.floor(n)
end

local function add(id, name, n)
    local inv = load(id)
    local o = Config.objets[name]
    if not inv or not o or weight(inv) + o.poids * n > Config.poids_max then
        return false
    end
    inv[name] = (inv[name] or 0) + n
    save(id, inv)
    return true
end

local function remove(id, name, n)
    local inv = load(id)
    if not inv or (inv[name] or 0) < n then
        return false
    end
    inv[name] = inv[name] - n
    save(id, inv)
    return true
end

local function find(word)
    if not word then
        return nil
    end
    word = word:lower()
    if Config.objets[word] then
        return word
    end
    for name, o in pairs(Config.objets) do
        if o.label:lower():find(word, 1, true) then
            return name
        end
    end
    return nil
end

local function shops()
    return json.decode(GetKvp("boutiques") or "[]")
end

local function near_shop(id)
    local x, y, z = GetPlayerCoords(id)
    for _, b in ipairs(shops()) do
        if math.sqrt((b.x - x) ^ 2 + (b.y - y) ^ 2 + (b.z - z) ^ 2) <= Config.distance_boutique then
            return b
        end
    end
    return nil
end

exports("addItem", add)
exports("removeItem", remove)
exports("getCount", function(id, name)
    local inv = load(id)
    return inv and inv[name] or 0
end)
exports("getInventory", load)

RegisterCommand("inv", function(src)
    local inv = load(src)
    if not inv then
        return
    end
    local parts = {}
    for name, n in pairs(inv) do
        parts[#parts + 1] = ("%s x%d"):format(Config.objets[name] and Config.objets[name].label or name, n)
    end
    table.sort(parts)
    Notify(src, ("Inventaire %.1f/%.0f kg"):format(weight(inv), Config.poids_max), #parts > 0 and table.concat(parts, ", ") or "vide", "info")
end)

RegisterCommand("utiliser", function(src, args)
    local name = find(args[1])
    local o = name and Config.objets[name]
    if not o or not o.usage then
        Notify(src, "Inventaire", "Usage : /utiliser <objet>", "info")
        return
    end
    local consumable = o.prix and not ({ telephone = true, radio = true, outils = true, briquet = true })[name]
    if (load(src)[name] or 0) < 1 or (consumable and not remove(src, name, 1)) then
        Notify(src, "Inventaire", "Tu n'as pas cet objet", "info")
        return
    end
    for _, id in ipairs(GetPlayersNear(src, 15.0)) do
        Notify(id, "* " .. GetPlayerName(src), o.usage, "me")
    end
end)

RegisterCommand("donner", function(src, args)
    local target, name, n = tonumber(args[1]), find(args[2]), count(args[3])
    if not target or not GetPlayerName(target) or not name or not n or target == src then
        Notify(src, "Inventaire", "Usage : /donner <id> <objet> [quantité]", "info")
        return
    end
    if GetDistance(src, target) > Config.distance_don then
        Notify(src, "Inventaire", "Rapproche-toi de la personne", "info")
        return
    end
    if not remove(src, name, n) then
        Notify(src, "Inventaire", "Quantité insuffisante", "info")
        return
    end
    if not add(target, name, n) then
        add(src, name, n)
        Notify(src, "Inventaire", "La personne est trop chargée", "info")
        return
    end
    local label = Config.objets[name].label
    Notify(src, "Inventaire", ("Tu donnes %s x%d à %s"):format(label, n, GetPlayerName(target)), "info")
    Notify(target, "Inventaire", ("%s te donne %s x%d"):format(GetPlayerName(src), label, n), "info")
end)

RegisterCommand("jeter", function(src, args)
    local name, n = find(args[1]), count(args[2])
    if not name or not n or not remove(src, name, n) then
        Notify(src, "Inventaire", "Usage : /jeter <objet> [quantité]", "info")
        return
    end
    Notify(src, "Inventaire", ("%s x%d jeté"):format(Config.objets[name].label, n), "info")
end)

RegisterCommand("acheter", function(src, args)
    local shop = near_shop(src)
    if not shop then
        Notify(src, "Boutique", "Aucune boutique à proximité", "info")
        return
    end
    local def = Config.boutiques[shop.type]
    local name, n = find(args[1]), count(args[2])
    local sold = false
    for _, item in ipairs(def.objets) do
        sold = sold or item == name
    end
    if not name or not n or not sold then
        local list = {}
        for _, item in ipairs(def.objets) do
            list[#list + 1] = ("%s %s"):format(item, exports.economie.format(Config.objets[item].prix))
        end
        Notify(src, def.label, table.concat(list, ", ") .. "   /acheter <objet> [qté]", "info")
        return
    end
    local price = Config.objets[name].prix * n
    local inv = load(src)
    if weight(inv) + Config.objets[name].poids * n > Config.poids_max then
        Notify(src, def.label, "Tu es trop chargé", "info")
        return
    end
    if not exports.economie.removeMoney(src, price, "liquide") then
        Notify(src, def.label, "Pas assez de liquide", "info")
        return
    end
    add(src, name, n)
    Notify(src, def.label, ("Achat : %s x%d pour %s"):format(Config.objets[name].label, n, exports.economie.format(price)), "info")
end)

RegisterCommand("boutique", function(src, args)
    local list = shops()
    if args[1] == "add" and Config.boutiques[args[2] or ""] and src ~= 0 then
        local x, y, z = GetPlayerCoords(src)
        list[#list + 1] = { type = args[2], x = x, y = y, z = z }
        SetKvp("boutiques", json.encode(list))
        Notify(src, "Staff", ("Boutique %d (%s) placée ici"):format(#list, args[2]), "staff")
    elseif args[1] == "del" and tonumber(args[2]) and list[tonumber(args[2])] then
        table.remove(list, tonumber(args[2]))
        SetKvp("boutiques", json.encode(list))
        Notify(src, "Staff", "Boutique supprimée", "staff")
    else
        local types = {}
        for t in pairs(Config.boutiques) do
            types[#types + 1] = t
        end
        table.sort(types)
        Notify(src, "Staff", ("%d boutique(s). /boutique add <%s> · /boutique del <n>"):format(#list, table.concat(types, "|")), "staff")
    end
end, true)

RegisterCommand("donnerobjet", function(src, args)
    local target, name, n = tonumber(args[1]), find(args[2]), count(args[3])
    if not target or not GetPlayerName(target) or not name or not n then
        Notify(src, "Staff", "Usage : /donnerobjet <id> <objet> [quantité]", "staff")
        return
    end
    if not add(target, name, n) then
        Notify(src, "Staff", "Inventaire plein", "staff")
        return
    end
    Notify(src, "Staff", ("%s reçoit %s x%d"):format(GetPlayerName(target), Config.objets[name].label, n), "staff")
    Notify(target, "Inventaire", ("Tu reçois %s x%d"):format(Config.objets[name].label, n), "info")
    print(("[staff] donnerobjet %s %s x%d"):format(GetPlayerName(target), name, n))
end, true)

RegisterCommand("fouiller", function(src, args)
    local target = tonumber(args[1])
    if not target or not GetPlayerName(target) or GetDistance(src, target) > Config.distance_don then
        Notify(src, "Inventaire", "Usage : /fouiller <id> (à proximité)", "info")
        return
    end
    local parts = {}
    for name, n in pairs(load(target)) do
        parts[#parts + 1] = ("%s x%d"):format(Config.objets[name] and Config.objets[name].label or name, n)
    end
    table.sort(parts)
    Notify(src, "Fouille " .. GetPlayerName(target), #parts > 0 and table.concat(parts, ", ") or "rien", "info")
    Notify(target, "Inventaire", GetPlayerName(src) .. " te fouille", "info")
end)
