local fouilles = {}

local function key(id)
    local account = GetPlayerAccount(id)
    local name = GetPlayerName(id)
    return account and name and ("inv:" .. account .. ":" .. name) or nil
end

local function stackable(name)
    local o = Config.objets[name]
    return o and not o.vetement and not o.unique
end

local function at(inv, s)
    for i, it in ipairs(inv.items) do
        if it.s == s then
            return it, i
        end
    end
    return nil
end

local function free(inv)
    for s = 1, Config.cases do
        if not at(inv, s) then
            return s
        end
    end
    return nil
end

local function weight(inv)
    local w = 0
    for _, it in ipairs(inv.items) do
        w = w + Config.objets[it.name].poids * it.n
    end
    return w
end

local function total(inv, name)
    local n = 0
    for _, it in ipairs(inv.items) do
        if it.name == name then
            n = n + it.n
        end
    end
    return n
end

local function default_meta(name)
    return { modele = 0, coloris = 0, label = Config.objets[name].label }
end

local function put(inv, name, n, meta)
    local o = Config.objets[name]
    if not o or weight(inv) + o.poids * n > Config.poids_max then
        return false
    end
    if stackable(name) then
        for _, it in ipairs(inv.items) do
            if it.name == name then
                it.n = it.n + n
                return true
            end
        end
        local s = free(inv)
        if not s then
            return false
        end
        inv.items[#inv.items + 1] = { s = s, name = name, n = n }
        return true
    end
    local slots = {}
    for s = 1, Config.cases do
        if #slots < n and not at(inv, s) then
            slots[#slots + 1] = s
        end
    end
    if #slots < n then
        return false
    end
    for _, s in ipairs(slots) do
        inv.items[#inv.items + 1] = { s = s, name = name, n = 1, m = meta or default_meta(name) }
    end
    return true
end

local function take(inv, name, n)
    if total(inv, name) < n then
        return false
    end
    for i = #inv.items, 1, -1 do
        local it = inv.items[i]
        if n > 0 and it.name == name then
            local k = math.min(n, it.n)
            it.n, n = it.n - k, n - k
            if it.n <= 0 then
                table.remove(inv.items, i)
            end
        end
    end
    return true
end

local function fresh()
    local inv = { v = 2, items = {}, porte = {} }
    local names = {}
    for name in pairs(Config.depart) do
        names[#names + 1] = name
    end
    table.sort(names)
    for _, name in ipairs(names) do
        put(inv, name, Config.depart[name])
    end
    return inv
end

local function load(id)
    local k = key(id)
    if not k then
        return nil
    end
    local raw = GetKvp(k)
    if not raw then
        local inv = fresh()
        SetKvp(k, json.encode(inv))
        return inv
    end
    local data = json.decode(raw)
    if data.v == 2 then
        local items = {}
        for _, it in ipairs(data.items or {}) do
            if Config.objets[it.name] then
                items[#items + 1] = it
            end
        end
        data.items, data.porte = items, data.porte or {}
        return data
    end
    local inv = { v = 2, items = {}, porte = {} }
    local names = {}
    for name in pairs(data) do
        names[#names + 1] = name
    end
    table.sort(names)
    for _, name in ipairs(names) do
        if Config.objets[name] and data[name] > 0 then
            put(inv, name, data[name])
        end
    end
    return inv
end

local function view(inv)
    local items, porte = {}, {}
    for _, it in ipairs(inv.items) do
        local o = Config.objets[it.name]
        items[#items + 1] = { s = it.s, nom = it.name, label = it.m and it.m.label or o.label, n = it.n, poids = o.poids, m = it.m }
    end
    for place, it in pairs(inv.porte) do
        porte[#porte + 1] = { place = place, nom = it.name, label = it.m.label, m = it.m }
    end
    return { cases = Config.cases, raccourcis = Config.raccourcis, poids = weight(inv), max = Config.poids_max, items = items, porte = porte }
end

local function tenue(id, inv)
    local list = {}
    for place, def in pairs(Config.emplacements) do
        if def.comp or def.prop then
            local it = inv.porte[place]
            list[#list + 1] = { place = place, comp = def.comp, prop = def.prop, porte = it ~= nil, modele = it and it.m.modele or 0, coloris = it and it.m.coloris or 0 }
        end
    end
    TriggerClientEvent("inv:tenue", id, list)
end

local function save(id, inv)
    SetKvp(key(id), json.encode(inv))
    TriggerClientEvent("inv:etat", id, view(inv))
end

local function count(n)
    n = tonumber(n or "1")
    if not n or n ~= n or n < 1 or n > 1000 then
        return nil
    end
    return math.floor(n)
end

local function slot(n)
    n = tonumber(n)
    return n and n == math.floor(n) and n >= 1 and n <= Config.cases and n or nil
end

local function amount(n, max)
    n = tonumber(n) or max
    return math.max(1, math.min(math.floor(n), max))
end

local function add(id, name, n, meta)
    local inv = load(id)
    if not inv or not put(inv, name, n, meta) then
        return false
    end
    save(id, inv)
    return true
end

local function remove(id, name, n)
    local inv = load(id)
    if not inv or not take(inv, name, n) then
        return false
    end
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

local function first_slot(inv, name)
    local best
    for _, it in ipairs(inv.items) do
        if it.name == name and (not best or it.s < best) then
            best = it.s
        end
    end
    return best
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

local function summary(inv)
    local parts = {}
    for _, it in ipairs(inv.items) do
        parts[#parts + 1] = ("%s x%d"):format(it.m and it.m.label or Config.objets[it.name].label, it.n)
    end
    table.sort(parts)
    return #parts > 0 and table.concat(parts, ", ") or nil
end

local function wear(src, inv, s)
    local it, i = at(inv, s)
    local o = it and Config.objets[it.name]
    if not o or not o.vetement then
        return false
    end
    table.remove(inv.items, i)
    local old = inv.porte[o.vetement]
    inv.porte[o.vetement] = { name = it.name, m = it.m }
    if old then
        inv.items[#inv.items + 1] = { s = s, name = old.name, n = 1, m = old.m }
    end
    save(src, inv)
    tenue(src, inv)
    for _, id in ipairs(GetPlayersNear(src, 15.0)) do
        Notify(id, "* " .. GetPlayerName(src), "enfile " .. it.m.label:lower(), "me")
    end
    return true
end

local function unwear(src, place)
    local inv = load(src)
    local old = inv and inv.porte[place]
    if not old then
        return
    end
    if not put(inv, old.name, 1, old.m) then
        Notify(src, "Inventaire", "Plus de place dans ton inventaire", "info")
        return
    end
    inv.porte[place] = nil
    save(src, inv)
    tenue(src, inv)
end

local function use(src, s)
    local inv = load(src)
    local it = inv and at(inv, s)
    if not it then
        return
    end
    if wear(src, inv, s) then
        return
    end
    local name = it.name
    local o = Config.objets[name]
    if not o.usage then
        Notify(src, "Inventaire", o.label .. " ne s'utilise pas", "info")
        return
    end
    if o.prix and not ({ telephone = true, radio = true, outils = true, briquet = true })[name] then
        take(inv, name, 1)
        save(src, inv)
    end
    for _, id in ipairs(GetPlayersNear(src, 15.0)) do
        Notify(id, "* " .. GetPlayerName(src), o.usage, "me")
    end
    TriggerEvent("itemUsed", src, name)
    if name == "carte_identite" or name == "permis" then
        local text = ("%s, citoyen n°%d%s"):format(GetPlayerName(src), src, name == "permis" and (", catégorie B, %d points"):format(exports.police.getPoints(src)) or "")
        for _, id in ipairs(GetPlayersNear(src, Config.distance_don)) do
            Notify(id, o.label, text, "info")
        end
    end
end

local function give(src, s, target, n)
    if not target or target == src or not GetPlayerName(target) then
        return "Personne à qui donner"
    end
    if GetDistance(src, target) > Config.distance_don then
        return "Rapproche-toi de la personne"
    end
    local a, b = load(src), load(target)
    local it, i = at(a, s)
    if not it or not b then
        return "Objet introuvable"
    end
    n = amount(n, it.n)
    if not put(b, it.name, n, it.m) then
        return "La personne est trop chargée"
    end
    it.n = it.n - n
    if it.n <= 0 then
        table.remove(a.items, i)
    end
    save(src, a)
    save(target, b)
    local label = it.m and it.m.label or Config.objets[it.name].label
    Notify(src, "Inventaire", ("Tu donnes %s x%d à %s"):format(label, n, GetPlayerName(target)), "info")
    Notify(target, "Inventaire", ("%s te donne %s x%d"):format(GetPlayerName(src), label, n), "info")
    return nil
end

local function drop(src, s, n)
    local inv = load(src)
    if not inv or not at(inv, s) then
        return
    end
    local it, i = at(inv, s)
    n = amount(n, it.n)
    it.n = it.n - n
    if it.n <= 0 then
        table.remove(inv.items, i)
    end
    save(src, inv)
    Notify(src, "Inventaire", ("%s x%d jeté"):format(it.m and it.m.label or Config.objets[it.name].label, n), "info")
end

local function move(src, from, to, n)
    local inv = load(src)
    from, to = slot(from), slot(to)
    if not inv or not from or not to or from == to then
        return
    end
    local a, ia = at(inv, from)
    if not a then
        return
    end
    local b = at(inv, to)
    n = amount(n, a.n)
    if b and b.name == a.name and stackable(a.name) then
        b.n = b.n + n
        a.n = a.n - n
        if a.n <= 0 then
            table.remove(inv.items, ia)
        end
    elseif not b and n < a.n then
        a.n = a.n - n
        inv.items[#inv.items + 1] = { s = to, name = a.name, n = n }
    elseif not b then
        a.s = to
    else
        a.s, b.s = to, from
    end
    save(src, inv)
end

local function catalogue(def)
    local list = {}
    if def.vetements then
        for i, v in ipairs(def.vetements) do
            list[#list + 1] = { i = i, nom = v.objet, label = v.label, prix = v.prix, poids = Config.objets[v.objet].poids, m = { modele = v.modele, coloris = v.coloris, label = v.label } }
        end
    else
        for i, name in ipairs(def.objets) do
            local o = Config.objets[name]
            list[#list + 1] = { i = i, nom = name, label = o.label, prix = o.prix, poids = o.poids }
        end
    end
    return list
end

local function buy(src, index, n)
    local shop = near_shop(src)
    if not shop then
        return "Aucune boutique à proximité"
    end
    local def = Config.boutiques[shop.type]
    local entry = catalogue(def)[tonumber(index) or 0]
    n = entry and (entry.m and 1 or count(n))
    if not entry or not n then
        return "Article introuvable"
    end
    local inv = load(src)
    if weight(inv) + entry.poids * n > Config.poids_max then
        return "Tu es trop chargé"
    end
    if entry.m and not free(inv) then
        return "Plus de place dans ton inventaire"
    end
    local price = entry.prix * n
    if not exports.economie.removeMoney(src, price, "liquide") then
        return "Pas assez de liquide"
    end
    put(inv, entry.nom, n, entry.m)
    save(src, inv)
    Notify(src, def.label, ("Achat : %s x%d pour %s"):format(entry.label, n, exports.economie.format(price)), "info")
    return nil
end

local function open_shop(src)
    local shop = near_shop(src)
    if not shop then
        return false
    end
    local def = Config.boutiques[shop.type]
    TriggerClientEvent("inv:boutique", src, { type = shop.type, label = def.label, articles = catalogue(def) })
    return true
end

local function search(src, target)
    if not target or target == src or not GetPlayerName(target) or GetDistance(src, target) > Config.distance_don then
        return false
    end
    local inv = load(target)
    fouilles[src] = target
    TriggerClientEvent("inv:cible", src, { id = target, nom = GetPlayerName(target), etat = view(inv) })
    Notify(target, "Inventaire", GetPlayerName(src) .. " te fouille", "info")
    return true, inv
end

exports("addItem", add)
exports("removeItem", remove)
exports("getCount", function(id, name)
    local inv = load(id)
    return inv and total(inv, name) or 0
end)
exports("getInventory", function(id)
    local inv = load(id)
    if not inv then
        return nil
    end
    local counts = {}
    for _, it in ipairs(inv.items) do
        counts[it.name] = (counts[it.name] or 0) + it.n
    end
    return counts
end)

local function same_piece(it, piece)
    return it.name == piece.name and it.m and it.m.modele == piece.modele and it.m.coloris == piece.coloris
end

local function has_piece(inv, piece)
    local o = Config.objets[piece.name]
    local worn = o and o.vetement and inv.porte[o.vetement]
    if worn and same_piece(worn, piece) then
        return true, nil
    end
    for _, it in ipairs(inv.items) do
        if same_piece(it, piece) then
            return true, it.s
        end
    end
    return false, nil
end

exports("getItems", function(id)
    local inv = load(id)
    local list = {}
    for _, it in ipairs(inv and inv.items or {}) do
        list[#list + 1] = { s = it.s, name = it.name, n = it.n, m = it.m }
    end
    return list
end)

exports("getWorn", function(id)
    local inv = load(id)
    local list = {}
    for place, it in pairs(inv and inv.porte or {}) do
        list[place] = { name = it.name, modele = it.m.modele, coloris = it.m.coloris, label = it.m.label }
    end
    return list
end)

exports("countPieces", function(id, pieces)
    local inv = load(id)
    local n = 0
    for _, piece in ipairs(pieces) do
        if inv and Config.objets[piece.name] and has_piece(inv, piece) then
            n = n + 1
        end
    end
    return n
end)

exports("wearPieces", function(id, pieces)
    local inv = load(id)
    local done, missing = 0, 0
    for _, piece in ipairs(pieces) do
        local ok, s = false, nil
        if inv and Config.objets[piece.name] then
            ok, s = has_piece(inv, piece)
        end
        if not ok then
            missing = missing + 1
        elseif s and wear(id, inv, s) then
            done = done + 1
        end
    end
    return done, missing
end)

AddEventHandler("characterSelected", function(id)
    local inv = load(id)
    if inv then
        tenue(id, inv)
    end
end)

AddEventHandler("playerDropped", function(id)
    fouilles[id] = nil
end)

RegisterNetEvent("inv:ouvrir", function(src)
    local inv = load(src)
    if inv then
        TriggerClientEvent("inv:etat", src, view(inv))
    end
end)

RegisterNetEvent("inv:deplacer", function(src, from, to, n)
    move(src, from, to, n)
end)

RegisterNetEvent("inv:utiliser", function(src, s)
    use(src, slot(s))
end)

RegisterNetEvent("inv:retirer", function(src, place)
    unwear(src, tostring(place))
end)

RegisterNetEvent("inv:donner", function(src, s, target, n)
    target = tonumber(target) or GetPlayersNear(src, Config.distance_don)[1]
    if target == src then
        target = GetPlayersNear(src, Config.distance_don)[2]
    end
    local err = give(src, slot(s), target, n)
    if err then
        Notify(src, "Inventaire", err, "info")
    end
end)

RegisterNetEvent("inv:jeter", function(src, s, n)
    drop(src, slot(s), n)
end)

RegisterNetEvent("inv:boutique", function(src)
    if not open_shop(src) then
        Notify(src, "Boutique", "Aucune boutique à proximité", "info")
    end
end)

RegisterNetEvent("inv:acheter", function(src, index, n)
    local err = buy(src, index, n)
    if err then
        Notify(src, "Boutique", err, "info")
    end
end)

RegisterNetEvent("inv:fouiller", function(src, target)
    if not search(src, tonumber(target)) then
        Notify(src, "Inventaire", "Personne à fouiller à proximité", "info")
    end
end)

RegisterNetEvent("inv:prendre", function(src, s, n)
    local target = fouilles[src]
    if not target or not GetPlayerName(target) or GetDistance(src, target) > Config.distance_don then
        fouilles[src] = nil
        return
    end
    local a, b = load(target), load(src)
    local it, i = at(a, slot(s) or 0)
    if not it then
        return
    end
    n = amount(n, it.n)
    if not put(b, it.name, n, it.m) then
        Notify(src, "Inventaire", "Tu es trop chargé", "info")
        return
    end
    it.n = it.n - n
    if it.n <= 0 then
        table.remove(a.items, i)
    end
    save(target, a)
    save(src, b)
    TriggerClientEvent("inv:cible", src, { id = target, nom = GetPlayerName(target), etat = view(a) })
end)

RegisterCommand("inv", function(src)
    local inv = load(src)
    if not inv then
        return
    end
    TriggerClientEvent("inv:etat", src, view(inv))
    Notify(src, ("Inventaire %.1f/%.0f kg"):format(weight(inv), Config.poids_max), summary(inv) or "vide", "info")
end)

RegisterCommand("utiliser", function(src, args)
    local name = find(args[1])
    local inv = load(src)
    local s = name and inv and first_slot(inv, name)
    if not s then
        Notify(src, "Inventaire", "Usage : /utiliser <objet> (que tu possèdes)", "info")
        return
    end
    use(src, s)
end)

RegisterCommand("retirer", function(src, args)
    if not args[1] or not Config.emplacements[args[1]] then
        local places = {}
        for place in pairs(Config.emplacements) do
            places[#places + 1] = place
        end
        table.sort(places)
        Notify(src, "Inventaire", "Usage : /retirer <" .. table.concat(places, "|") .. ">", "info")
        return
    end
    unwear(src, args[1])
end)

RegisterCommand("donner", function(src, args)
    local target, name, n = tonumber(args[1]), find(args[2]), count(args[3])
    local inv = load(src)
    local s = name and inv and first_slot(inv, name)
    if not target or not s or not n then
        Notify(src, "Inventaire", "Usage : /donner <id> <objet> [quantité]", "info")
        return
    end
    local err = give(src, s, target, n)
    if err then
        Notify(src, "Inventaire", err, "info")
    end
end)

RegisterCommand("jeter", function(src, args)
    local name, n = find(args[1]), count(args[2])
    local inv = load(src)
    local s = name and inv and first_slot(inv, name)
    if not s or not n then
        Notify(src, "Inventaire", "Usage : /jeter <objet> [quantité]", "info")
        return
    end
    drop(src, s, n)
end)

RegisterCommand("acheter", function(src, args)
    local shop = near_shop(src)
    if not shop then
        Notify(src, "Boutique", "Aucune boutique à proximité", "info")
        return
    end
    local def = Config.boutiques[shop.type]
    local list = catalogue(def)
    local index = tonumber(args[1])
    if not index then
        local name = find(args[1])
        for _, e in ipairs(list) do
            index = index or (name and e.nom == name and not e.m and e.i)
        end
    end
    if not index then
        open_shop(src)
        local parts = {}
        for _, e in ipairs(list) do
            parts[#parts + 1] = ("%d %s %s"):format(e.i, e.label, exports.economie.format(e.prix))
        end
        Notify(src, def.label, table.concat(parts, ", ") .. "   /acheter <n°|objet> [qté]", "info")
        return
    end
    local err = buy(src, index, args[2])
    if err then
        Notify(src, def.label, err, "info")
    end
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

RegisterCommand("retirerobjet", function(src, args)
    local target, name, n = tonumber(args[1]), find(args[2]), count(args[3])
    if not target or not GetPlayerName(target) or not name or not n then
        Notify(src, "Staff", "Usage : /retirerobjet <id> <objet> [quantité]", "staff")
        return
    end
    if not remove(target, name, n) then
        Notify(src, "Staff", ("%s n'a pas %s x%d"):format(GetPlayerName(target), Config.objets[name].label, n), "staff")
        return
    end
    Notify(src, "Staff", ("%s perd %s x%d"):format(GetPlayerName(target), Config.objets[name].label, n), "staff")
    print(("[staff] retirerobjet %s %s x%d"):format(GetPlayerName(target), name, n))
end, true)

RegisterCommand("invjoueur", function(src, args)
    local target = tonumber(args[1])
    local inv = target and GetPlayerName(target) and load(target)
    if not inv then
        Notify(src, "Staff", "Usage : /invjoueur <id>", "staff")
        return
    end
    Notify(src, ("Inventaire %s %.1f kg"):format(GetPlayerName(target), weight(inv)), summary(inv) or "vide", "staff")
end, true)

RegisterCommand("fouiller", function(src, args)
    local ok, inv = search(src, tonumber(args[1]))
    if not ok then
        Notify(src, "Inventaire", "Usage : /fouiller <id> (à proximité)", "info")
        return
    end
    Notify(src, "Fouille " .. GetPlayerName(tonumber(args[1])), summary(inv) or "rien", "info")
end)
