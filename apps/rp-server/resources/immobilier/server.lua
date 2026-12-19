local function owner(id)
    local account = GetPlayerAccount(id)
    return account and (account .. ":" .. GetPlayerName(id)) or nil
end

local function load()
    return json.decode(GetKvp("proprietes") or "[]")
end

local function store(list)
    SetKvp("proprietes", json.encode(list))
end

local function money(n)
    return exports.economie.format(n)
end

local function nearest(id)
    local x, y, z = GetPlayerCoords(id)
    if not x then
        return nil
    end
    local list = load()
    for i, p in ipairs(list) do
        if math.sqrt((p.x - x) ^ 2 + (p.y - y) ^ 2 + (p.z - z) ^ 2) <= Config.distance then
            return i, p, list
        end
    end
    return nil
end

local function allowed(id, p)
    local me = owner(id)
    if p.proprietaire == me then
        return true
    end
    for _, k in ipairs(p.cles or {}) do
        if k == me then
            return true
        end
    end
    return false
end

local function stash_count(stash)
    local n = 0
    for _, v in pairs(stash) do
        n = n + v
    end
    return n
end

RegisterCommand("propriete", function(src, args)
    if args[1] == "add" and src ~= 0 then
        local price = tonumber(args[2])
        local name = table.concat(args, " ", 3)
        if not price or price < 1 or name == "" then
            Notify(src, "Staff", "Usage : /propriete add <prix> <nom>", "staff")
            return
        end
        local list = load()
        local x, y, z = GetPlayerCoords(src)
        list[#list + 1] = { nom = name, prix = math.floor(price), x = x, y = y, z = z, cles = {}, coffre = {} }
        store(list)
        Notify(src, "Staff", ("Propriété %d « %s » à %s placée ici"):format(#list, name, money(price)), "staff")
    elseif args[1] == "del" and tonumber(args[2]) then
        local list = load()
        if table.remove(list, tonumber(args[2])) then
            store(list)
            Notify(src, "Staff", "Propriété supprimée", "staff")
        end
    else
        local list = load()
        for i, p in ipairs(list) do
            Notify(src, "Propriété " .. i, ("%s, %s, %s"):format(p.nom, money(p.prix), p.nomproprio or "à vendre"), "staff")
        end
        Notify(src, "Staff", ("%d propriété(s). /propriete add <prix> <nom> · /propriete del <n>"):format(#list), "staff")
    end
end, true)

RegisterCommand("immo", function(src)
    local _, p = nearest(src)
    if not p then
        Notify(src, "Immobilier", "Aucune propriété ici", "info")
        return
    end
    Notify(src, p.nom, p.proprietaire and ("Propriétaire : " .. p.nomproprio) or ("À vendre : %s  (/acheterpropriete)"):format(money(p.prix)), "info")
end)

RegisterCommand("acheterpropriete", function(src)
    local i, p, list = nearest(src)
    if not p or p.proprietaire then
        Notify(src, "Immobilier", "Aucune propriété à vendre ici", "info")
        return
    end
    if not exports.economie.removeMoney(src, p.prix, "banque", "Achat " .. p.nom) then
        Notify(src, "Immobilier", "Solde bancaire insuffisant", "info")
        return
    end
    p.proprietaire, p.nomproprio, p.cles, p.coffre = owner(src), GetPlayerName(src), {}, {}
    list[i] = p
    store(list)
    Notify(src, "Immobilier", ("Tu es propriétaire de %s"):format(p.nom), "info")
    print(("%s achète %s pour %d"):format(GetPlayerName(src), p.nom, p.prix))
end)

RegisterCommand("vendrepropriete", function(src)
    local i, p, list = nearest(src)
    if not p or p.proprietaire ~= owner(src) then
        Notify(src, "Immobilier", "Tu n'es pas propriétaire ici", "info")
        return
    end
    local back = math.floor(p.prix * Config.revente)
    exports.economie.addMoney(src, back, "banque", "Vente " .. p.nom)
    p.proprietaire, p.nomproprio, p.cles, p.coffre = nil, nil, {}, {}
    list[i] = p
    store(list)
    Notify(src, "Immobilier", ("%s revendue %s"):format(p.nom, money(back)), "info")
end)

RegisterCommand("proprietes", function(src)
    local parts = {}
    for _, p in ipairs(load()) do
        if allowed(src, p) then
            parts[#parts + 1] = p.nom .. (p.proprietaire == owner(src) and "" or " (clés)")
        end
    end
    Notify(src, "Immobilier", #parts > 0 and table.concat(parts, ", ") or "aucune", "info")
end)

RegisterCommand("clesmaison", function(src, args)
    local i, p, list = nearest(src)
    local target = tonumber(args[1])
    if not p or p.proprietaire ~= owner(src) or not target or not GetPlayerName(target) or target == src then
        Notify(src, "Immobilier", "Usage : /clesmaison <id> (devant ta propriété)", "info")
        return
    end
    p.cles = p.cles or {}
    p.cles[#p.cles + 1] = owner(target)
    list[i] = p
    store(list)
    Notify(src, "Immobilier", "Double des clés donné à " .. GetPlayerName(target), "info")
    Notify(target, "Immobilier", ("%s te donne les clés de %s"):format(GetPlayerName(src), p.nom), "info")
end)

RegisterCommand("coffre", function(src, args)
    local i, p, list = nearest(src)
    if not p or not allowed(src, p) then
        Notify(src, "Coffre", "Aucun coffre accessible ici", "info")
        return
    end
    p.coffre = p.coffre or {}
    local action, item, n = args[1], args[2], math.floor(tonumber(args[3] or "1") or 0)
    if (action == "deposer" or action == "retirer") and item and n >= 1 then
        if action == "deposer" then
            if stash_count(p.coffre) + n > Config.coffre_max then
                Notify(src, "Coffre", "Coffre plein", "info")
                return
            end
            if not exports.inventaire.removeItem(src, item, n) then
                Notify(src, "Coffre", "Tu n'as pas ça sur toi (nom exact, ex : pain)", "info")
                return
            end
            p.coffre[item] = (p.coffre[item] or 0) + n
        else
            if (p.coffre[item] or 0) < n then
                Notify(src, "Coffre", "Pas assez dans le coffre", "info")
                return
            end
            if not exports.inventaire.addItem(src, item, n) then
                Notify(src, "Coffre", "Tu es trop chargé", "info")
                return
            end
            p.coffre[item] = p.coffre[item] - n
            if p.coffre[item] <= 0 then
                p.coffre[item] = nil
            end
        end
        list[i] = p
        store(list)
    end
    local parts = {}
    for name, v in pairs(p.coffre) do
        parts[#parts + 1] = name .. " x" .. v
    end
    table.sort(parts)
    Notify(src, ("Coffre %d/%d"):format(stash_count(p.coffre), Config.coffre_max), (#parts > 0 and table.concat(parts, ", ") or "vide") .. "   /coffre deposer|retirer <objet> [qté]", "info")
end)
