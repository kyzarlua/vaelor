local function key(id)
    local account = GetPlayerAccount(id)
    local name = GetPlayerName(id)
    return account and name and ("tenues:" .. account .. ":" .. name) or nil
end

local function load(id)
    local k = key(id)
    return k and json.decode(GetKvp(k) or "[]") or nil
end

local function store(id, list)
    SetKvp(key(id), json.encode(list))
end

local function clean(name)
    name = tostring(name or ""):gsub("[%c]", " "):gsub("^%s+", ""):gsub("%s+$", "")
    if name == "" then
        return nil
    end
    return name:sub(1, Config.nom_max)
end

local function index(list, name)
    for i, t in ipairs(list) do
        if t.nom:lower() == name:lower() then
            return i
        end
    end
    return nil
end

local function send(id)
    local list = load(id)
    if not list then
        return
    end
    local lines = {}
    for _, t in ipairs(list) do
        lines[#lines + 1] = ("%s\t%d\t%d"):format(t.nom, exports.inventaire.countPieces(id, t.pieces), #t.pieces)
    end
    TriggerClientEvent("garderobe:ouvrir", id, table.concat(lines, "\n"))
end

local function save(id, name)
    local list = load(id)
    name = clean(name)
    if not list or not name then
        return
    end
    local pieces = {}
    local worn = exports.inventaire.getWorn(id)
    local places = {}
    for place in pairs(worn) do
        places[#places + 1] = place
    end
    table.sort(places)
    for _, place in ipairs(places) do
        local p = worn[place]
        pieces[#pieces + 1] = { name = p.name, modele = p.modele, coloris = p.coloris, label = p.label }
    end
    if #pieces == 0 then
        Notify(id, "Garde-robe", "Tu ne portes aucune pièce", "info")
        return
    end
    local i = index(list, name)
    if not i and #list >= Config.max then
        Notify(id, "Garde-robe", ("Maximum %d tenues, supprime-en une"):format(Config.max), "info")
        return
    end
    list[i or #list + 1] = { nom = name, pieces = pieces }
    store(id, list)
    Notify(id, "Garde-robe", ("Tenue « %s » enregistrée (%d pièces)"):format(name, #pieces), "info")
    send(id)
end

local function wear(id, name)
    local list = load(id)
    local i = list and clean(name) and index(list, clean(name))
    if not i then
        Notify(id, "Garde-robe", "Tenue introuvable", "info")
        return
    end
    local done, missing = exports.inventaire.wearPieces(id, list[i].pieces)
    local text = ("%d pièce(s) enfilée(s)"):format(done)
    if missing > 0 then
        text = text .. (", %d absente(s) de ton inventaire"):format(missing)
    end
    Notify(id, "Tenue « " .. list[i].nom .. " »", text, "info")
    send(id)
end

local function delete(id, name)
    local list = load(id)
    local i = list and clean(name) and index(list, clean(name))
    if not i then
        Notify(id, "Garde-robe", "Tenue introuvable", "info")
        return
    end
    local old = table.remove(list, i)
    store(id, list)
    Notify(id, "Garde-robe", ("Tenue « %s » supprimée"):format(old.nom), "info")
    send(id)
end

RegisterNetEvent("garderobe:ouvrir", send)

RegisterNetEvent("garderobe:sauver", save)

RegisterNetEvent("garderobe:mettre", wear)

RegisterNetEvent("garderobe:suppr", delete)

RegisterCommand("garderobe", function(src, args)
    local action = args[1] and args[1]:lower()
    local name = table.concat(args, " ", 2)
    if action == "sauver" then
        save(src, name)
    elseif action == "mettre" then
        wear(src, name)
    elseif action == "suppr" then
        delete(src, name)
    else
        send(src)
    end
end)
