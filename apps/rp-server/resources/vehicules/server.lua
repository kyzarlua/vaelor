local function owner(id)
    local account = GetPlayerAccount(id)
    return account and (account .. ":" .. GetPlayerName(id)) or nil
end

local function registry()
    return json.decode(GetKvp("registre") or "{}")
end

local function store(reg)
    SetKvp("registre", json.encode(reg))
end

local function plate()
    local reg = registry()
    local letters = "ABCDEFGHJKLMNPRSTUVWXYZ"
    while true do
        local p = ""
        for i = 1, 3 do
            local n = math.random(#letters)
            p = p .. letters:sub(n, n)
        end
        p = p .. math.random(100, 999)
        if not reg[p] then
            return p
        end
    end
end

local function concessions()
    return json.decode(GetKvp("concessions") or "[]")
end

local function near_concession(id)
    local list = concessions()
    if #list == 0 then
        return true
    end
    local x, y, z = GetPlayerCoords(id)
    for _, c in ipairs(list) do
        if math.sqrt((c.x - x) ^ 2 + (c.y - y) ^ 2 + (c.z - z) ^ 2) <= Config.distance_concession then
            return true
        end
    end
    return false
end

local function give(id, model)
    local reg = registry()
    local p = plate()
    reg[p] = { modele = model, proprietaire = owner(id), nom = GetPlayerName(id), cles = {} }
    store(reg)
    return p
end

local function has_key(id, v)
    local me = owner(id)
    if v.proprietaire == me then
        return true
    end
    for _, k in ipairs(v.cles) do
        if k == me then
            return true
        end
    end
    return false
end

exports("getVehicles", function(id)
    local me, list = owner(id), {}
    for p, v in pairs(registry()) do
        if has_key(id, v) then
            list[#list + 1] = { plaque = p, modele = v.modele, proprietaire = v.proprietaire == me }
        end
    end
    return list
end)

exports("giveVehicle", give)

RegisterCommand("concession", function(src, args)
    if args[1] == "add" and IsPlayerStaff(src) and src ~= 0 then
        local list = concessions()
        local x, y, z = GetPlayerCoords(src)
        list[#list + 1] = { x = x, y = y, z = z }
        SetKvp("concessions", json.encode(list))
        Notify(src, "Staff", ("Concession %d placée ici"):format(#list), "staff")
        return
    end
    local names = {}
    for name, m in pairs(Config.modeles) do
        names[#names + 1] = { name, m }
    end
    table.sort(names, function(a, b) return a[2].prix < b[2].prix end)
    local parts = {}
    for _, e in ipairs(names) do
        parts[#parts + 1] = ("%s (%s) %s"):format(e[1], e[2].label, exports.economie.format(e[2].prix))
    end
    Notify(src, "Concession", table.concat(parts, ", ") .. "   /acheterveh <modele>", "info")
end)

RegisterCommand("acheterveh", function(src, args)
    local model = args[1] and args[1]:lower()
    local m = model and Config.modeles[model]
    if not m then
        Notify(src, "Concession", "Usage : /acheterveh <modele>  (/concession pour la liste)", "info")
        return
    end
    if not near_concession(src) then
        Notify(src, "Concession", "Aucune concession à proximité", "info")
        return
    end
    if not exports.economie.removeMoney(src, m.prix, "banque", "Achat véhicule") then
        Notify(src, "Concession", "Solde bancaire insuffisant", "info")
        return
    end
    local p = give(src, model)
    Notify(src, "Concession", ("%s acheté, plaque %s"):format(m.label, p), "info")
    print(("%s achète %s (%s)"):format(GetPlayerName(src), model, p))
end)

RegisterCommand("vehicules", function(src)
    local parts = {}
    local me = owner(src)
    for p, v in pairs(registry()) do
        if has_key(src, v) then
            parts[#parts + 1] = ("%s %s%s"):format(p, Config.modeles[v.modele] and Config.modeles[v.modele].label or v.modele, (v.proprietaire == me and "" or " (clés)") .. (v.fourriere and " (fourrière)" or ""))
        end
    end
    table.sort(parts)
    Notify(src, "Véhicules", #parts > 0 and table.concat(parts, ", ") or "aucun", "info")
end)

RegisterCommand("cles", function(src, args)
    local p, target = args[1] and args[1]:upper(), tonumber(args[2])
    local reg = registry()
    local v = p and reg[p]
    if not v or v.proprietaire ~= owner(src) or not target or not GetPlayerName(target) or target == src then
        Notify(src, "Véhicules", "Usage : /cles <plaque> <id>", "info")
        return
    end
    if GetDistance(src, target) > Config.distance_cles then
        Notify(src, "Véhicules", "Rapproche-toi de la personne", "info")
        return
    end
    v.cles[#v.cles + 1] = owner(target)
    store(reg)
    Notify(src, "Véhicules", ("Double des clés %s donné à %s"):format(p, GetPlayerName(target)), "info")
    Notify(target, "Véhicules", ("%s te donne un double des clés %s"):format(GetPlayerName(src), p), "info")
end)

RegisterCommand("cederveh", function(src, args)
    local p, target = args[1] and args[1]:upper(), tonumber(args[2])
    local reg = registry()
    local v = p and reg[p]
    if not v or v.proprietaire ~= owner(src) or not target or not GetPlayerName(target) or target == src then
        Notify(src, "Véhicules", "Usage : /cederveh <plaque> <id>", "info")
        return
    end
    if GetDistance(src, target) > Config.distance_cles then
        Notify(src, "Véhicules", "Rapproche-toi de la personne", "info")
        return
    end
    v.proprietaire, v.nom, v.cles = owner(target), GetPlayerName(target), {}
    store(reg)
    Notify(src, "Véhicules", ("%s cédé à %s"):format(p, GetPlayerName(target)), "info")
    Notify(target, "Véhicules", ("%s te cède le véhicule %s"):format(GetPlayerName(src), p), "info")
    print(("%s cède %s à %s"):format(GetPlayerName(src), p, GetPlayerName(target)))
end)

RegisterCommand("revendre", function(src, args)
    local p = args[1] and args[1]:upper()
    local reg = registry()
    local v = p and reg[p]
    if not v or v.proprietaire ~= owner(src) then
        Notify(src, "Véhicules", "Usage : /revendre <plaque>", "info")
        return
    end
    if v.fourriere then
        Notify(src, "Véhicules", p .. " est en fourrière", "info")
        return
    end
    if not near_concession(src) then
        Notify(src, "Véhicules", "Va à une concession pour revendre", "info")
        return
    end
    local m = Config.modeles[v.modele]
    local n = m and math.floor(m.prix * Config.revente) or 0
    reg[p] = nil
    store(reg)
    if n > 0 then
        exports.economie.addMoney(src, n, "banque", "Revente " .. p)
    end
    Notify(src, "Véhicules", ("%s revendu %s"):format(p, exports.economie.format(n)), "info")
    print(("%s revend %s pour %d"):format(GetPlayerName(src), p, n))
end)

RegisterCommand("retirercles", function(src, args)
    local p = args[1] and args[1]:upper()
    local reg = registry()
    local v = p and reg[p]
    if not v or v.proprietaire ~= owner(src) then
        Notify(src, "Véhicules", "Usage : /retirercles <plaque>", "info")
        return
    end
    v.cles = {}
    store(reg)
    Notify(src, "Véhicules", ("Serrures de %s changées, doubles annulés"):format(p), "info")
end)

RegisterCommand("plaque", function(src, args)
    local onduty = src == 0 or IsPlayerStaff(src) or exports.metiers.isOnDuty(src, "police")
    if not onduty then
        Notify(src, "Véhicules", "Réservé à la police en service", "info")
        return
    end
    local p = args[1] and args[1]:upper()
    local v = p and registry()[p]
    if not v then
        Notify(src, "Fichier", "Plaque inconnue", "info")
        return
    end
    Notify(src, "Fichier " .. p, ("%s, propriétaire : %s"):format(Config.modeles[v.modele] and Config.modeles[v.modele].label or v.modele, v.nom), "info")
end)

RegisterCommand("fourriere", function(src, args)
    if not (src == 0 or IsPlayerStaff(src) or exports.metiers.isOnDuty(src, "police")) then
        Notify(src, "Véhicules", "Réservé à la police en service", "info")
        return
    end
    local p = args[1] and args[1]:upper()
    local reg = registry()
    local v = p and reg[p]
    if not v then
        Notify(src, "Fourrière", "Usage : /fourriere <plaque>", "info")
        return
    end
    v.fourriere = true
    store(reg)
    Notify(src, "Fourrière", p .. " envoyé en fourrière", "info")
    for _, id in ipairs(GetPlayers()) do
        if owner(id) == v.proprietaire then
            Notify(id, "Fourrière", ("Ton véhicule %s a été mis en fourrière (%s)"):format(p, exports.economie.format(Config.fourriere)), "info")
        end
    end
    print(("[police] fourriere %s par %s"):format(p, src == 0 and "console" or GetPlayerName(src)))
end)

RegisterCommand("recupveh", function(src, args)
    local p = args[1] and args[1]:upper()
    local reg = registry()
    local v = p and reg[p]
    if not v or v.proprietaire ~= owner(src) or not v.fourriere then
        Notify(src, "Fourrière", "Usage : /recupveh <plaque> (véhicule en fourrière)", "info")
        return
    end
    if not near_concession(src) then
        Notify(src, "Fourrière", "Va à une concession pour récupérer ton véhicule", "info")
        return
    end
    if not exports.economie.removeMoney(src, Config.fourriere, "banque", "Fourrière " .. p) then
        Notify(src, "Fourrière", "Solde insuffisant : " .. exports.economie.format(Config.fourriere), "info")
        return
    end
    v.fourriere = nil
    store(reg)
    Notify(src, "Fourrière", p .. " récupéré", "info")
    print(("%s récupère %s de la fourrière"):format(GetPlayerName(src), p))
end)

RegisterCommand("coffreveh", function(src, args)
    local p = args[1] and args[1]:upper()
    local reg = registry()
    local v = p and reg[p]
    if not v or not has_key(src, v) then
        Notify(src, "Coffre", "Usage : /coffreveh <plaque> [deposer|retirer <objet> [qté]]", "info")
        return
    end
    if v.fourriere then
        Notify(src, "Coffre", p .. " est en fourrière", "info")
        return
    end
    v.coffre = v.coffre or {}
    local used = 0
    for _, n in pairs(v.coffre) do
        used = used + n
    end
    local action, item, n = args[2], args[3], math.floor(tonumber(args[4] or "1") or 0)
    if (action == "deposer" or action == "retirer") and item and n >= 1 then
        if action == "deposer" then
            if used + n > Config.coffre then
                Notify(src, "Coffre", "Coffre plein", "info")
                return
            end
            if not exports.inventaire.removeItem(src, item, n) then
                Notify(src, "Coffre", "Tu n'as pas ça sur toi (nom exact, ex : pain)", "info")
                return
            end
            v.coffre[item] = (v.coffre[item] or 0) + n
            used = used + n
        else
            if (v.coffre[item] or 0) < n then
                Notify(src, "Coffre", "Pas assez dans le coffre", "info")
                return
            end
            if not exports.inventaire.addItem(src, item, n) then
                Notify(src, "Coffre", "Tu es trop chargé", "info")
                return
            end
            v.coffre[item] = v.coffre[item] - n
            if v.coffre[item] <= 0 then
                v.coffre[item] = nil
            end
            used = used - n
        end
        store(reg)
    end
    local parts = {}
    for name, c in pairs(v.coffre) do
        parts[#parts + 1] = name .. " x" .. c
    end
    table.sort(parts)
    Notify(src, ("Coffre %s %d/%d"):format(p, used, Config.coffre), #parts > 0 and table.concat(parts, ", ") or "vide", "info")
end)

RegisterCommand("donnerveh", function(src, args)
    local target, model = tonumber(args[1]), args[2] and args[2]:lower()
    if not target or not GetPlayerName(target) or not Config.modeles[model or ""] then
        Notify(src, "Staff", "Usage : /donnerveh <id> <modele>", "staff")
        return
    end
    local p = give(target, model)
    Notify(src, "Staff", ("%s reçoit %s (%s)"):format(GetPlayerName(target), model, p), "staff")
    Notify(target, "Véhicules", ("Tu reçois un véhicule : %s, plaque %s"):format(Config.modeles[model].label, p), "info")
    print(("[staff] donnerveh %s %s %s"):format(GetPlayerName(target), model, p))
end, true)

RegisterCommand("supprveh", function(src, args)
    local p = args[1] and args[1]:upper()
    local reg = registry()
    if not p or not reg[p] then
        Notify(src, "Staff", "Usage : /supprveh <plaque>", "staff")
        return
    end
    reg[p] = nil
    store(reg)
    Notify(src, "Staff", p .. " supprimé du registre", "staff")
end, true)
