local function owner(id)
    local account = GetPlayerAccount(id)
    local name = GetPlayerName(id)
    return account and name and (account .. ":" .. name) or nil
end

local function vehicle(plate)
    local raw = plate and GetKvp("veh:" .. plate)
    return raw and json.decode(raw) or nil
end

local function store(plate, v)
    SetKvp("veh:" .. plate, json.encode(v))
end

local function owned(me)
    return json.decode(GetKvp("plaques:" .. me) or "[]")
end

local function plate()
    local letters = "ABCDEFGHJKLMNPRSTUVWXYZ"
    while true do
        local p = "Q"
        for _ = 1, 2 do
            local n = math.random(#letters)
            p = p .. letters:sub(n, n)
        end
        p = p .. math.random(100, 999)
        if not GetKvp("veh:" .. p) then
            return p
        end
    end
end

local function key_meta(p)
    return { plaque = p, label = "Clé " .. p }
end

local function key_plates(id)
    local set = {}
    for _, it in ipairs(exports.inventaire.getItems(id)) do
        if it.name == "cle" and it.m and it.m.plaque then
            set[it.m.plaque] = true
        end
    end
    return set
end

local function access(id, p)
    local v = vehicle(p)
    if not v then
        return nil
    end
    if v.proprio == owner(id) then
        return v, true
    end
    return key_plates(id)[p] and v or nil, false
end

local function send(id)
    local me = owner(id)
    if not me then
        return
    end
    local plates, seen = {}, {}
    for _, p in ipairs(owned(me)) do
        plates[#plates + 1] = p
        seen[p] = true
    end
    for p in pairs(key_plates(id)) do
        if not seen[p] then
            plates[#plates + 1] = p
        end
    end
    table.sort(plates)
    local lines = {}
    for _, p in ipairs(plates) do
        local v = vehicle(p)
        if v then
            lines[#lines + 1] = ("%s\t%s\t%d\t%s\t%d"):format(p, Config.modeles[v.modele] or v.modele, v.sorti and 1 or 0, v.garage, v.proprio == me and 1 or 0)
        end
    end
    TriggerClientEvent("garage:ouvrir", id, table.concat(lines, "\n"))
end

local function give(id, model, colors)
    local me = owner(id)
    local p = plate()
    store(p, { modele = model, couleurs = colors, sorti = false, garage = Config.garage_defaut, proprio = me })
    local list = owned(me)
    list[#list + 1] = p
    SetKvp("plaques:" .. me, json.encode(list))
    return p
end

local function color(n)
    n = tonumber(n)
    return n and n == math.floor(n) and n >= 0 and n <= 160 and n or Config.couleur_defaut
end

RegisterNetEvent("garage:ouvrir", send)

RegisterNetEvent("garage:sortir", function(src, p)
    local v = access(src, tostring(p))
    if not v then
        Notify(src, "Garage", "Véhicule introuvable ou sans clé", "info")
    elseif v.sorti then
        Notify(src, "Garage", "Ce véhicule est déjà sorti", "info")
    else
        v.sorti = true
        store(p, v)
        TriggerClientEvent("veh:spawn", src, v.modele, p, v.couleurs)
        Notify(src, "Garage", ("%s %s sorti"):format(Config.modeles[v.modele] or v.modele, p), "info")
    end
    send(src)
end)

RegisterNetEvent("garage:ranger", function(src, p)
    local v = access(src, tostring(p))
    if not v then
        Notify(src, "Garage", "Véhicule introuvable ou sans clé", "info")
    elseif not v.sorti then
        Notify(src, "Garage", "Ce véhicule est déjà rangé", "info")
    else
        v.sorti = false
        store(p, v)
        Notify(src, "Garage", ("%s %s rangé"):format(Config.modeles[v.modele] or v.modele, p), "info")
    end
    send(src)
end)

RegisterCommand("garage", send)

RegisterCommand("donnercle", function(src, args)
    local target, p = tonumber(args[1]), args[2] and args[2]:upper()
    local v, mine = access(src, p)
    if not target or not GetPlayerName(target) or target == src or not v then
        Notify(src, "Garage", "Usage : /donnercle <id> <plaque>", "info")
        return
    end
    if not mine then
        Notify(src, "Garage", "Seul le propriétaire donne une clé", "info")
        return
    end
    if GetDistance(src, target) > Config.distance_cle then
        Notify(src, "Garage", "Rapproche-toi de la personne", "info")
        return
    end
    if key_plates(target)[p] then
        Notify(src, "Garage", "La personne a déjà cette clé", "info")
        return
    end
    if not exports.inventaire.addItem(target, "cle", 1, key_meta(p)) then
        Notify(src, "Garage", "Inventaire de la personne plein", "info")
        return
    end
    Notify(src, "Garage", ("Clé %s donnée à %s"):format(p, GetPlayerName(target)), "info")
    Notify(target, "Garage", ("%s te donne la clé %s"):format(GetPlayerName(src), p), "info")
end)

RegisterCommand("donnergarage", function(src, args)
    local target, model = tonumber(args[1]), args[2] and args[2]:lower()
    if not target or not GetPlayerName(target) or not Config.modeles[model or ""] then
        Notify(src, "Staff", "Usage : /donnergarage <id> <modele> [couleur1] [couleur2]", "staff")
        return
    end
    local p = give(target, model, { color(args[3]), color(args[4]) })
    local keyed = exports.inventaire.addItem(target, "cle", 1, key_meta(p))
    Notify(src, "Staff", ("%s reçoit %s (%s)"):format(GetPlayerName(target), model, p), "staff")
    Notify(target, "Garage", ("Tu reçois un véhicule : %s, plaque %s%s"):format(Config.modeles[model], p, keyed and "" or " (inventaire plein, pas de clé)"), "info")
    print(("[staff] donnergarage %s %s %s"):format(GetPlayerName(target), model, p))
end, true)
