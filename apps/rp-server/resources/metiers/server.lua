local duty = {}
local calls = {}
local cmds = {}
local register = RegisterCommand
local function RegisterCommand(name, fn, restricted)
    cmds[name] = fn
    register(name, fn, restricted)
end

local function key(id)
    local account = GetPlayerAccount(id)
    return account and ("job:" .. account .. ":" .. GetPlayerName(id)) or nil
end

local function get(id)
    local k = key(id)
    if not k then
        return nil
    end
    local t = json.decode(GetKvp(k) or "null") or { nom = "chomeur", grade = 1 }
    if not Config.metiers[t.nom] or not Config.metiers[t.nom].grades[t.grade] then
        t = { nom = "chomeur", grade = 1 }
    end
    return t
end

local function set(id, nom, grade)
    SetKvp(key(id), json.encode({ nom = nom, grade = grade }))
    duty[id] = nil
    TriggerClientEvent("rp:metier", id, Config.metiers[nom].label, Config.metiers[nom].grades[grade].label)
end

local function label(t)
    local m = Config.metiers[t.nom]
    return m.label .. " - " .. m.grades[t.grade].label
end

local function money(n)
    return exports.economie.format(n)
end

local function society(nom)
    return tonumber(GetKvp("societe:" .. nom) or "0")
end

local function add_society(nom, n)
    SetKvp("societe:" .. nom, tostring(society(nom) + n))
end

exports("getJob", function(id)
    local t = get(id)
    if not t then
        return nil
    end
    return t.nom, t.grade, duty[id] == true
end)

exports("isOnDuty", function(id, nom)
    local t = get(id)
    return t ~= nil and duty[id] == true and (nom == nil or t.nom == nom)
end)

AddEventHandler("characterSelected", function(id)
    local t = get(id)
    TriggerClientEvent("rp:metier", id, Config.metiers[t.nom].label, Config.metiers[t.nom].grades[t.grade].label)
end)

AddEventHandler("playerDropped", function(id)
    duty[id] = nil
end)

CreateThread(function()
    while true do
        Wait(Config.paie_minutes * 60000)
        for _, id in ipairs(GetPlayers()) do
            local t = get(id)
            if t and (t.nom == "chomeur" or duty[id]) then
                local pay = Config.metiers[t.nom].grades[t.grade].salaire
                exports.economie.addMoney(id, pay, "banque", "Salaire")
                Notify(id, "Paie", ("Salaire versé : %s (%s)"):format(money(pay), label(t)), "info")
            end
        end
    end
end)

RegisterCommand("metier", function(src)
    local t = get(src)
    if t then
        Notify(src, "Métier", label(t) .. (duty[src] and " (en service)" or ""), "info")
    end
end)

RegisterCommand("metiers", function(src)
    local names = {}
    for nom, m in pairs(Config.metiers) do
        names[#names + 1] = nom .. " (" .. #m.grades .. " grades)"
    end
    table.sort(names)
    Notify(src, "Métiers", table.concat(names, ", "), "info")
end)

RegisterCommand("setjob", function(src, args)
    local target, nom, grade = tonumber(args[1]), args[2], tonumber(args[3] or "1")
    local m = nom and Config.metiers[nom]
    if not target or not GetPlayerName(target) or not m or not m.grades[grade] then
        Notify(src, "Staff", "Usage : /setjob <id> <metier> [grade]  (/metiers pour la liste)", "staff")
        return
    end
    set(target, nom, grade)
    Notify(target, "Métier", "Nouveau poste : " .. label({ nom = nom, grade = grade }), "info")
    Notify(src, "Staff", ("%s : %s"):format(GetPlayerName(target), label({ nom = nom, grade = grade })), "staff")
    print(("[staff] setjob %s %s %d"):format(GetPlayerName(target), nom, grade))
end, true)

local function boss(src)
    local t = get(src)
    if not t or not Config.metiers[t.nom].grades[t.grade].patron then
        Notify(src, "Métier", "Réservé au patron", "info")
        return nil
    end
    return t
end

RegisterCommand("recruter", function(src, args)
    local t = boss(src)
    local target, grade = tonumber(args[1]), tonumber(args[2] or "1")
    if not t then
        return
    end
    if not target or not GetPlayerName(target) or not Config.metiers[t.nom].grades[grade] or grade >= t.grade then
        Notify(src, "Métier", "Usage : /recruter <id> [grade inférieur au tien]", "info")
        return
    end
    set(target, t.nom, grade)
    Notify(target, "Métier", ("%s t'a embauché : %s"):format(GetPlayerName(src), label({ nom = t.nom, grade = grade })), "info")
    Notify(src, "Métier", GetPlayerName(target) .. " embauché", "info")
end)

RegisterCommand("virer", function(src, args)
    local t = boss(src)
    local target = tonumber(args[1])
    if not t then
        return
    end
    local other = target and get(target)
    if not other or other.nom ~= t.nom or target == src then
        Notify(src, "Métier", "Usage : /virer <id> (employé de ton entreprise)", "info")
        return
    end
    set(target, "chomeur", 1)
    Notify(target, "Métier", "Tu as été licencié", "info")
    Notify(src, "Métier", GetPlayerName(target) .. " licencié", "info")
end)

RegisterCommand("service", function(src)
    local t = get(src)
    if not t or t.nom == "chomeur" then
        Notify(src, "Métier", "Tu n'as pas de métier", "info")
        return
    end
    duty[src] = not duty[src] or nil
    Notify(src, "Métier", duty[src] and "Prise de service" or "Fin de service", "info")
    print(("%s %s service (%s)"):format(GetPlayerName(src), duty[src] and "prend" or "quitte", t.nom))
end)

RegisterCommand("urgence", function(src, args, raw)
    if raw == "" then
        Notify(src, "911", "Usage : /urgence <message>", "info")
        return
    end
    local x, y = GetPlayerCoords(src)
    local sent = 0
    for _, id in ipairs(GetPlayers()) do
        local t = get(id)
        if t and duty[id] and Config.metiers[t.nom].urgence then
            Notify(id, "911 - " .. GetPlayerName(src), ("%s  (pos %d, %d)"):format(raw, math.floor(x), math.floor(y)), "radio")
            sent = sent + 1
        end
    end
    table.insert(calls, 1, { id = src, nom = GetPlayerName(src), msg = raw, x = x, y = y, h = os.date("%H:%M") })
    calls[9] = nil
    Notify(src, "911", sent > 0 and "Appel transmis aux services en service" or "Aucune unité disponible", "info")
    print(("911 de %s : %s"):format(GetPlayerName(src), raw))
end)

RegisterCommand("facture", function(src, args)
    local t = get(src)
    local target, n = tonumber(args[1]), tonumber(args[2])
    if not t or t.nom == "chomeur" or not duty[src] then
        Notify(src, "Facture", "Il faut être en service", "info")
        return
    end
    if not target or not GetPlayerName(target) or not n or n < 1 or target == src then
        Notify(src, "Facture", "Usage : /facture <id> <montant> [motif]", "info")
        return
    end
    if GetDistance(src, target) > Config.distance_facture then
        Notify(src, "Facture", "Rapproche-toi du client", "info")
        return
    end
    local motif = table.concat(args, " ", 3)
    local k = "factures:" .. GetPlayerAccount(target) .. ":" .. GetPlayerName(target)
    local list = json.decode(GetKvp(k) or "[]")
    list[#list + 1] = { societe = t.nom, montant = math.floor(n), motif = motif, auteur = GetPlayerName(src) }
    SetKvp(k, json.encode(list))
    Notify(target, "Facture", ("%s : %s %s (/factures)"):format(Config.metiers[t.nom].label, money(n), motif), "info")
    Notify(src, "Facture", "Facture envoyée", "info")
end)

local function bills(id)
    local k = "factures:" .. GetPlayerAccount(id) .. ":" .. GetPlayerName(id)
    return k, json.decode(GetKvp(k) or "[]")
end

RegisterCommand("factures", function(src)
    local _, list = bills(src)
    if #list == 0 then
        Notify(src, "Factures", "Aucune facture", "info")
        return
    end
    for i, f in ipairs(list) do
        Notify(src, "Facture " .. i, ("%s : %s %s"):format(Config.metiers[f.societe] and Config.metiers[f.societe].label or f.societe, money(f.montant), f.motif), "info")
    end
    Notify(src, "Factures", "/payerfacture <n>", "info")
end)

RegisterCommand("payerfacture", function(src, args)
    local k, list = bills(src)
    local i = tonumber(args[1])
    local f = i and list[i]
    if not f then
        Notify(src, "Factures", "Usage : /payerfacture <n>", "info")
        return
    end
    if not exports.economie.removeMoney(src, f.montant, "banque", "Facture") then
        Notify(src, "Factures", "Solde bancaire insuffisant", "info")
        return
    end
    table.remove(list, i)
    SetKvp(k, json.encode(list))
    add_society(f.societe, f.montant)
    Notify(src, "Factures", "Facture payée : " .. money(f.montant), "info")
    print(("facture payée %s -> %s : %d"):format(GetPlayerName(src), f.societe, f.montant))
end)

RegisterCommand("societe", function(src, args)
    local t = boss(src)
    if not t then
        return
    end
    local n = tonumber(args[2])
    if args[1] == "retirer" and n and n >= 1 then
        if society(t.nom) < n then
            Notify(src, "Société", "Fonds insuffisants", "info")
            return
        end
        add_society(t.nom, -math.floor(n))
        exports.economie.addMoney(src, n, "banque")
    elseif args[1] == "deposer" and n and n >= 1 then
        if not exports.economie.removeMoney(src, n, "banque") then
            Notify(src, "Société", "Solde insuffisant", "info")
            return
        end
        add_society(t.nom, math.floor(n))
    end
    Notify(src, "Société", ("%s : %s   (/societe retirer|deposer <montant>)"):format(Config.metiers[t.nom].label, money(society(t.nom))), "info")
end)

local function nearby(src)
    local list = {}
    for _, id in ipairs(GetPlayersNear(src, Config.distance_facture)) do
        if id ~= src then
            list[#list + 1] = { id = id, d = math.floor(GetDistance(src, id)) }
        end
    end
    table.sort(list, function(a, b) return a.d < b.d end)
    return list
end

local function send_menu(src)
    local t = get(src)
    if not t then
        return
    end
    local m = Config.metiers[t.nom]
    local team = {}
    for _, id in ipairs(GetPlayers()) do
        local o = get(id)
        if o and duty[id] and o.nom == t.nom then
            team[#team + 1] = GetPlayerName(id) .. "\t" .. m.grades[o.grade].label
        end
    end
    local open = 0
    for _, c in ipairs(calls) do
        open = open + (c.pris and 0 or 1)
    end
    local _, list = bills(src)
    TriggerClientEvent("metier:menu", src, t.nom, m.label, m.grades[t.grade].label, m.grades[t.grade].salaire, duty[src] and "1" or "0", m.grades[t.grade].patron and "1" or "0", m.urgence and "1" or "0", open, #list, table.concat(team, "\n"))
end

local function send_bills(src)
    local _, list = bills(src)
    local lines = {}
    for i, f in ipairs(list) do
        lines[i] = ("%s\t%s\t%d"):format(Config.metiers[f.societe] and Config.metiers[f.societe].label or f.societe, f.motif or "", f.montant)
    end
    local _, bank = exports.economie.getMoney(src)
    TriggerClientEvent("metier:factures", src, bank or 0, table.concat(lines, "\n"))
end

local function send_society(src)
    local t = boss(src)
    if not t then
        return
    end
    local lines = {}
    for _, id in ipairs(GetPlayers()) do
        local o = get(id)
        if o and o.nom == t.nom then
            lines[#lines + 1] = ("%s\t%s\t%d\t%s\t%s\t%s"):format(id, GetPlayerName(id), o.grade, Config.metiers[o.nom].grades[o.grade].label, duty[id] and "1" or "0", id == src and "1" or "0")
        end
    end
    TriggerClientEvent("metier:societe", src, society(t.nom), Config.paie_minutes, Config.metiers[t.nom].grades[t.grade].salaire, table.concat(lines, "\n"))
end

local function send_calls(src)
    local t = get(src)
    if not t or not Config.metiers[t.nom].urgence then
        return
    end
    local units = 0
    for _, id in ipairs(GetPlayers()) do
        local o = get(id)
        if o and duty[id] and Config.metiers[o.nom].urgence then
            units = units + 1
        end
    end
    local x, y = GetPlayerCoords(src)
    local lines = {}
    for i, c in ipairs(calls) do
        lines[i] = ("%s\t%s\t%d\t%s\t%s"):format(c.h, c.nom, math.floor(math.sqrt((c.x - x) ^ 2 + (c.y - y) ^ 2)), c.msg, c.pris and ("pris par " .. c.pris) or "")
    end
    TriggerClientEvent("metier:urgences", src, units, table.concat(lines, "\n"))
end

RegisterNetEvent("metier:menu", function(src)
    send_menu(src)
end)

RegisterNetEvent("metier:clients", function(src)
    local lines = {}
    for _, c in ipairs(nearby(src)) do
        lines[#lines + 1] = ("%s\t%s\t%d"):format(c.id, GetPlayerName(c.id), c.d)
    end
    TriggerClientEvent("metier:clients", src, table.concat(lines, "\n"))
end)

RegisterNetEvent("metier:service", function(src)
    cmds.service(src, {})
    send_menu(src)
end)

RegisterNetEvent("metier:facturer", function(src, id, n, motif)
    cmds.facture(src, { tostring(id), tostring(n), tostring(motif or "") })
end)

RegisterNetEvent("metier:factures", function(src)
    send_bills(src)
end)

RegisterNetEvent("metier:payer", function(src, i)
    cmds.payerfacture(src, { tostring(i) })
    send_bills(src)
end)

RegisterNetEvent("metier:urgences", function(src)
    send_calls(src)
end)

RegisterNetEvent("metier:prendre", function(src, i)
    local t = get(src)
    local c = calls[tonumber(i) or 0]
    if not t or not duty[src] or not Config.metiers[t.nom].urgence or not c or c.pris then
        return
    end
    c.pris = GetPlayerName(src)
    if GetPlayerName(c.id) == c.nom then
        Notify(c.id, "911", ("%s (%s) est en route"):format(c.pris, Config.metiers[t.nom].label), "info")
    end
    Notify(src, "911", ("Appel pris : %s (pos %d, %d)"):format(c.nom, math.floor(c.x), math.floor(c.y)), "info")
    send_calls(src)
end)

RegisterNetEvent("metier:alerte", function(src)
    local t = get(src)
    if not t or not duty[src] or not Config.metiers[t.nom].urgence then
        Notify(src, "Radio", "Il faut être en service", "info")
        return
    end
    local x, y = GetPlayerCoords(src)
    for _, id in ipairs(GetPlayers()) do
        local o = get(id)
        if o and duty[id] and o.nom == t.nom then
            Notify(id, "Alerte radio - " .. GetPlayerName(src), ("Demande de renfort (pos %d, %d)"):format(math.floor(x), math.floor(y)), "radio")
        end
    end
end)

RegisterNetEvent("metier:societe", function(src)
    send_society(src)
end)

RegisterNetEvent("metier:depot", function(src, n)
    cmds.societe(src, { "deposer", tostring(n) })
    send_society(src)
end)

RegisterNetEvent("metier:retrait", function(src, n)
    cmds.societe(src, { "retirer", tostring(n) })
    send_society(src)
end)

RegisterNetEvent("metier:grade", function(src, id, grade)
    cmds.recruter(src, { tostring(id), tostring(grade) })
    send_society(src)
end)

RegisterNetEvent("metier:recruter", function(src)
    local t = boss(src)
    if not t then
        return
    end
    for _, c in ipairs(nearby(src)) do
        local o = get(c.id)
        if o and o.nom ~= t.nom then
            cmds.recruter(src, { tostring(c.id), "1" })
            send_society(src)
            return
        end
    end
    Notify(src, "Métier", "Personne à recruter à proximité", "info")
end)

RegisterNetEvent("metier:virer", function(src, id)
    cmds.virer(src, { tostring(id) })
    send_society(src)
end)
