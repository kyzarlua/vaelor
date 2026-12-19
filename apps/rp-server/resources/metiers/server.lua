local duty = {}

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
