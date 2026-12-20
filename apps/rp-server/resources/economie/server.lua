local function key(id)
    local account = GetPlayerAccount(id)
    if not account then
        return nil
    end
    return account .. ":" .. GetPlayerName(id)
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
    local t = { liquide = Config.depart.liquide, banque = Config.depart.banque }
    SetKvp(k, json.encode(t))
    return t
end

local function save(id, t, label)
    local old = json.decode(GetKvp(key(id)) or "{}")
    local diff = t.banque - (old.banque or t.banque)
    if diff ~= 0 then
        t.historique = old.historique or {}
        table.insert(t.historique, 1, { d = diff, l = label or "Opération", h = os.date("%d/%m %H:%M") })
        t.historique[Config.historique + 1] = nil
    else
        t.historique = old.historique
    end
    SetKvp(key(id), json.encode(t))
    TriggerClientEvent("rp:argent", id, t.liquide, t.banque)
end

local function fmt(n)
    local s = tostring(math.floor(n))
    local out = s:reverse():gsub("(%d%d%d)", "%1 "):reverse():gsub("^ ", "")
    return out .. " " .. Config.devise
end

local function amount(v)
    local n = tonumber(v)
    if not n or n ~= n or n < 1 or n > 1000000000 then
        return nil
    end
    return math.floor(n)
end

local function account_of(v)
    if v == "banque" or v == "bank" then
        return "banque"
    end
    return "liquide"
end

local function atms()
    return json.decode(GetKvp("atms") or "[]")
end

local function near_atm(id)
    local list = atms()
    if #list == 0 then
        return true
    end
    local x, y, z = GetPlayerCoords(id)
    for _, a in ipairs(list) do
        if math.sqrt((a.x - x) ^ 2 + (a.y - y) ^ 2 + (a.z - z) ^ 2) <= Config.distance_atm then
            return true
        end
    end
    return false
end

exports("format", fmt)

exports("getMoney", function(id)
    local t = load(id)
    if not t then
        return nil
    end
    return t.liquide, t.banque
end)

exports("addMoney", function(id, n, compte, label)
    local t = load(id)
    n = amount(n)
    if not t or not n then
        return false
    end
    compte = account_of(compte)
    t[compte] = t[compte] + n
    save(id, t, label)
    return true
end)

exports("removeMoney", function(id, n, compte, label)
    local t = load(id)
    n = amount(n)
    compte = account_of(compte)
    if not t or not n or t[compte] < n then
        return false
    end
    t[compte] = t[compte] - n
    save(id, t, label)
    return true
end)

local function rib(id)
    local k = key(id)
    if not k then
        return nil
    end
    local h = 0
    for i = 1, #k do
        h = (h * 31 + k:byte(i)) % 90000000
    end
    local r = h + 10000000
    while GetKvp("rib:" .. r) and GetKvp("rib:" .. r) ~= k do
        r = r % 99999999 + 1
    end
    SetKvp("rib:" .. r, k)
    return tostring(r)
end

local function online(k)
    for _, id in ipairs(GetPlayers()) do
        if key(id) == k then
            return id
        end
    end
    return nil
end

AddEventHandler("characterSelected", function(id)
    rib(id)
    local t = load(id)
    TriggerClientEvent("rp:argent", id, t.liquide, t.banque)
end)

RegisterCommand("argent", function(src)
    local t = load(src)
    if t then
        Notify(src, "Argent", ("Liquide : %s   Banque : %s"):format(fmt(t.liquide), fmt(t.banque)), "info")
    end
end)

RegisterCommand("payer", function(src, args)
    local target, n = tonumber(args[1]), amount(args[2])
    if not target or not n or target == src or not GetPlayerName(target) then
        Notify(src, "Argent", "Usage : /payer <id> <montant>", "info")
        return
    end
    if GetDistance(src, target) > Config.distance_paiement then
        Notify(src, "Argent", "Rapproche-toi de la personne", "info")
        return
    end
    local from, to = load(src), load(target)
    if from.liquide < n then
        Notify(src, "Argent", "Pas assez de liquide sur toi", "info")
        return
    end
    from.liquide, to.liquide = from.liquide - n, to.liquide + n
    save(src, from)
    save(target, to)
    Notify(src, "Argent", ("Tu as donné %s à %s"):format(fmt(n), GetPlayerName(target)), "info")
    Notify(target, "Argent", ("%s t'a donné %s"):format(GetPlayerName(src), fmt(n)), "info")
    print(("%s paie %s à %s"):format(GetPlayerName(src), fmt(n), GetPlayerName(target)))
end)

RegisterCommand("virement", function(src, args)
    local target, n = tonumber(args[1]), amount(args[2])
    if not target or not n or target == src or not GetPlayerName(target) then
        Notify(src, "Banque", "Usage : /virement <id> <montant>", "info")
        return
    end
    local from, to = load(src), load(target)
    if from.banque < n then
        Notify(src, "Banque", "Solde insuffisant", "info")
        return
    end
    from.banque, to.banque = from.banque - n, to.banque + n
    save(src, from, "Virement à " .. GetPlayerName(target))
    save(target, to, "Virement de " .. GetPlayerName(src))
    Notify(src, "Banque", ("Virement de %s envoyé à %s"):format(fmt(n), GetPlayerName(target)), "info")
    Notify(target, "Banque", ("Virement reçu de %s : %s"):format(GetPlayerName(src), fmt(n)), "info")
    print(("virement %s : %s -> %s"):format(fmt(n), GetPlayerName(src), GetPlayerName(target)))
end)

RegisterCommand("rib", function(src)
    local r = rib(src)
    if r then
        Notify(src, "Banque", "Ton RIB : " .. r, "info")
    end
end)

RegisterCommand("virementrib", function(src, args)
    local r, n = args[1], amount(args[2])
    local k = r and GetKvp("rib:" .. r)
    if not k or not n or k == key(src) then
        Notify(src, "Banque", "Usage : /virementrib <rib> <montant>", "info")
        return
    end
    local from = load(src)
    if from.banque < n then
        Notify(src, "Banque", "Solde insuffisant", "info")
        return
    end
    local target = online(k)
    local name = k:match(":(.*)$")
    from.banque = from.banque - n
    save(src, from, "Virement à " .. name)
    if target then
        local to = load(target)
        to.banque = to.banque + n
        save(target, to, "Virement de " .. GetPlayerName(src))
        Notify(target, "Banque", ("Virement reçu de %s : %s"):format(GetPlayerName(src), fmt(n)), "info")
    else
        local to = json.decode(GetKvp(k))
        to.banque = to.banque + n
        to.historique = to.historique or {}
        table.insert(to.historique, 1, { d = n, l = "Virement de " .. GetPlayerName(src), h = os.date("%d/%m %H:%M") })
        to.historique[Config.historique + 1] = nil
        SetKvp(k, json.encode(to))
    end
    Notify(src, "Banque", ("Virement de %s envoyé à %s"):format(fmt(n), name), "info")
    print(("virementrib %s : %s -> %s"):format(fmt(n), GetPlayerName(src), name))
end)

local function move(src, n, from, to, label)
    if not n then
        Notify(src, "Banque", ("Usage : /%s <montant>"):format(label), "info")
        return
    end
    if not near_atm(src) then
        Notify(src, "Banque", "Aucun distributeur à proximité", "info")
        return
    end
    local t = load(src)
    if t[from] < n then
        Notify(src, "Banque", "Montant indisponible", "info")
        return
    end
    t[from], t[to] = t[from] - n, t[to] + n
    save(src, t, label == "depot" and "Dépôt" or "Retrait")
    Notify(src, "Banque", ("Liquide : %s   Banque : %s"):format(fmt(t.liquide), fmt(t.banque)), "info")
end

RegisterCommand("depot", function(src, args)
    move(src, amount(args[1]), "liquide", "banque", "depot")
end)

RegisterCommand("retrait", function(src, args)
    move(src, amount(args[1]), "banque", "liquide", "retrait")
end)

RegisterCommand("donnerargent", function(src, args)
    local target, n = tonumber(args[1]), amount(args[2])
    if not target or not n or not GetPlayerName(target) then
        Notify(src, "Staff", "Usage : /donnerargent <id> <montant> [liquide|banque]", "staff")
        return
    end
    local t = load(target)
    local compte = account_of(args[3])
    t[compte] = t[compte] + n
    save(target, t, "Crédit administratif")
    Notify(src, "Staff", ("%s reçoit %s (%s)"):format(GetPlayerName(target), fmt(n), compte), "staff")
    print(("[staff] %s donne %s (%s) à %s"):format(src == 0 and "console" or GetPlayerAccount(src), fmt(n), compte, GetPlayerName(target)))
end, true)

RegisterCommand("retirerargent", function(src, args)
    local target, n = tonumber(args[1]), amount(args[2])
    if not target or not n or not GetPlayerName(target) then
        Notify(src, "Staff", "Usage : /retirerargent <id> <montant> [liquide|banque]", "staff")
        return
    end
    local t = load(target)
    local compte = account_of(args[3])
    t[compte] = math.max(0, t[compte] - n)
    save(target, t, "Débit administratif")
    Notify(src, "Staff", ("%s perd %s (%s)"):format(GetPlayerName(target), fmt(n), compte), "staff")
    print(("[staff] %s retire %s (%s) à %s"):format(src == 0 and "console" or GetPlayerAccount(src), fmt(n), compte, GetPlayerName(target)))
end, true)

RegisterCommand("atm", function(src, args)
    local list = atms()
    if args[1] == "add" and src ~= 0 then
        local x, y, z = GetPlayerCoords(src)
        list[#list + 1] = { x = x, y = y, z = z }
        SetKvp("atms", json.encode(list))
        Notify(src, "Staff", ("Distributeur %d placé ici"):format(#list), "staff")
    elseif args[1] == "del" and tonumber(args[2]) and list[tonumber(args[2])] then
        table.remove(list, tonumber(args[2]))
        SetKvp("atms", json.encode(list))
        Notify(src, "Staff", "Distributeur supprimé", "staff")
    else
        Notify(src, "Staff", ("%d distributeur(s). /atm add (ici) · /atm del <n>"):format(#list), "staff")
    end
end, true)

RegisterCommand("releve", function(src)
    local t = load(src)
    if not t then
        return
    end
    Notify(src, "Banque", "Solde : " .. fmt(t.banque), "info")
    for _, e in ipairs(t.historique or {}) do
        Notify(src, e.h, ("%s%s  %s"):format(e.d > 0 and "+" or "-", fmt(math.abs(e.d)), e.l), "info")
    end
end)

local function loan_key(id)
    return "pret:" .. GetPlayerAccount(id) .. ":" .. GetPlayerName(id)
end

local function debt(id)
    return tonumber(GetKvp(loan_key(id))) or 0
end

RegisterCommand("pret", function(src, args)
    local n = amount(args[1])
    local due = debt(src)
    if not n then
        Notify(src, "Banque", due > 0
            and ("Reste à rembourser : %s (%s prélevés toutes les %g min, /rembourser)"):format(fmt(due), fmt(Config.pret.echeance), Config.pret.minutes)
            or ("Aucun prêt en cours. /pret <montant> jusqu'à %s, taux %d %%"):format(fmt(Config.pret.max), Config.pret.taux), "info")
        return
    end
    if due > 0 then
        Notify(src, "Banque", "Rembourse ton prêt en cours d'abord (" .. fmt(due) .. ")", "info")
        return
    end
    if n > Config.pret.max then
        Notify(src, "Banque", "Montant maximum : " .. fmt(Config.pret.max), "info")
        return
    end
    local total = math.floor(n * (100 + Config.pret.taux) / 100)
    SetKvp(loan_key(src), tostring(total))
    exports.economie.addMoney(src, n, "banque", "Prêt bancaire")
    Notify(src, "Banque", ("Prêt de %s accordé. À rembourser : %s"):format(fmt(n), fmt(total)), "info")
    print(("[banque] pret %s %d (du %d)"):format(GetPlayerName(src), n, total))
end)

RegisterCommand("rembourser", function(src, args)
    local due = debt(src)
    local n = amount(args[1])
    if due == 0 then
        Notify(src, "Banque", "Aucun prêt en cours", "info")
        return
    end
    if not n then
        Notify(src, "Banque", "Usage : /rembourser <montant>", "info")
        return
    end
    n = math.min(n, due)
    if not exports.economie.removeMoney(src, n, "banque", "Remboursement prêt") then
        Notify(src, "Banque", "Solde bancaire insuffisant", "info")
        return
    end
    SetKvp(loan_key(src), tostring(due - n))
    Notify(src, "Banque", due - n > 0 and ("Reste à rembourser : %s"):format(fmt(due - n)) or "Prêt entièrement remboursé", "info")
end)

CreateThread(function()
    while true do
        Wait(Config.pret.minutes * 60000)
        for _, id in ipairs(GetPlayers()) do
            local due = GetPlayerAccount(id) and debt(id) or 0
            if due > 0 then
                local n = math.min(Config.pret.echeance, due)
                if exports.economie.removeMoney(id, n, "banque", "Échéance prêt") then
                    SetKvp(loan_key(id), tostring(due - n))
                    Notify(id, "Banque", due - n > 0 and ("Échéance de %s prélevée, reste %s"):format(fmt(n), fmt(due - n)) or "Dernière échéance prélevée, prêt remboursé", "info")
                else
                    Notify(id, "Banque", ("Échéance de %s impayée : solde insuffisant"):format(fmt(n)), "info")
                end
            end
        end
    end
end)
