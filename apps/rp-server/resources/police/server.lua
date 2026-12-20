local cmds = {}
local register = RegisterCommand
local function RegisterCommand(name, fn, restricted)
    cmds[name] = fn
    register(name, fn, restricted)
end

local function allowed(src)
    return src == 0 or IsPlayerStaff(src) or exports.metiers.isOnDuty(src, "police")
end

local function key(id)
    return "casier:" .. GetPlayerAccount(id) .. ":" .. GetPlayerName(id)
end

local function record(id, kind, motif, agent, montant)
    local list = json.decode(GetKvp(key(id)) or "[]")
    table.insert(list, 1, { t = kind, m = motif, a = agent, n = montant, h = os.date("%d/%m %H:%M") })
    SetKvp(key(id), json.encode(list))
end

local function target(src, args, usage)
    local id = tonumber(args[1])
    if not allowed(src) then
        Notify(src, "Police", "Réservé à la police en service", "info")
    elseif not id or not GetPlayerName(id) or id == src then
        Notify(src, "Police", usage, "info")
    elseif src ~= 0 and GetDistance(src, id) > Config.distance then
        Notify(src, "Police", "Rapproche-toi de la personne", "info")
    else
        return id
    end
end

local function agent(src)
    return src == 0 and "console" or GetPlayerName(src)
end

RegisterCommand("amende", function(src, args)
    local id = target(src, args, "Usage : /amende <id> <montant> <motif>")
    local n = tonumber(args[2])
    if not id then
        return
    end
    local motif = table.concat(args, " ", 3)
    if not n or n < 1 or n > Config.amende_max or motif == "" then
        Notify(src, "Police", ("Usage : /amende <id> <montant 1-%d> <motif>"):format(Config.amende_max), "info")
        return
    end
    n = math.floor(n)
    if not exports.economie.removeMoney(id, n, "banque", "Amende LSPD") then
        Notify(src, "Police", "Solde insuffisant, amende refusée", "info")
        return
    end
    record(id, "Amende", motif, agent(src), n)
    Notify(id, "LSPD", ("Amende de %s : %s"):format(exports.economie.format(n), motif), "info")
    Notify(src, "Police", "Amende enregistrée", "info")
    print(("[police] amende %s %d (%s) par %s"):format(GetPlayerName(id), n, motif, agent(src)))
end)

RegisterCommand("arrestation", function(src, args)
    local id = target(src, args, "Usage : /arrestation <id> <motif>")
    if not id then
        return
    end
    local motif = table.concat(args, " ", 2)
    if motif == "" then
        Notify(src, "Police", "Usage : /arrestation <id> <motif>", "info")
        return
    end
    record(id, "Arrestation", motif, agent(src))
    Notify(id, "LSPD", "Tu es en état d'arrestation : " .. motif, "info")
    Notify(src, "Police", "Arrestation inscrite au casier", "info")
    print(("[police] arrestation %s (%s) par %s"):format(GetPlayerName(id), motif, agent(src)))
end)

RegisterCommand("casier", function(src, args)
    local id = tonumber(args[1]) or src
    if id ~= src and not allowed(src) then
        Notify(src, "Police", "Réservé à la police en service", "info")
        return
    end
    if not GetPlayerName(id) or id == 0 then
        Notify(src, "Police", "Usage : /casier [id]", "info")
        return
    end
    local list = json.decode(GetKvp(key(id)) or "[]")
    if #list == 0 then
        Notify(src, "Casier de " .. GetPlayerName(id), "Casier vierge", "info")
        return
    end
    local lines = {}
    for i = 1, math.min(#list, Config.casier_affiche) do
        local e = list[i]
        lines[#lines + 1] = ("%s %s : %s%s"):format(e.h, e.t, e.m, e.n and (" (" .. exports.economie.format(e.n) .. ")") or "")
    end
    Notify(src, ("Casier de %s (%d)"):format(GetPlayerName(id), #list), table.concat(lines, "\n"), "info")
end)

local function points_key(id)
    return "points:" .. GetPlayerAccount(id) .. ":" .. GetPlayerName(id)
end

local function points(id)
    return tonumber(GetKvp(points_key(id))) or Config.points_permis
end

exports("getPoints", points)

RegisterCommand("points", function(src, args)
    local id = target(src, args, "Usage : /points <id> <nombre> <motif>")
    local n = tonumber(args[2])
    if not id then
        return
    end
    local motif = table.concat(args, " ", 3)
    if not n or n < 1 or n > Config.points_permis or motif == "" then
        Notify(src, "Police", ("Usage : /points <id> <1-%d> <motif>"):format(Config.points_permis), "info")
        return
    end
    if exports.inventaire.getCount(id, "permis") < 1 then
        Notify(src, "Police", "Cette personne n'a pas de permis", "info")
        return
    end
    local left = math.max(points(id) - math.floor(n), 0)
    SetKvp(points_key(id), tostring(left))
    record(id, ("Retrait de %d points"):format(n), motif, agent(src))
    if left == 0 then
        exports.inventaire.removeItem(id, "permis", exports.inventaire.getCount(id, "permis"))
        Notify(id, "LSPD", "Permis suspendu : plus aucun point (" .. motif .. ")", "info")
        Notify(src, "Police", "Permis suspendu et retiré", "info")
    else
        Notify(id, "LSPD", ("Retrait de %d points : %s. Il te reste %d points"):format(n, motif, left), "info")
        Notify(src, "Police", ("Points retirés, reste %d"):format(left), "info")
    end
    print(("[police] points %s -%d (%s) par %s"):format(GetPlayerName(id), n, motif, agent(src)))
end)

RegisterCommand("rendrepermis", function(src, args)
    local id = target(src, args, "Usage : /rendrepermis <id>")
    if not id then
        return
    end
    if exports.inventaire.getCount(id, "permis") < 1 and not exports.inventaire.addItem(id, "permis", 1) then
        Notify(src, "Police", "Inventaire de la personne plein", "info")
        return
    end
    SetKvp(points_key(id), tostring(Config.points_permis))
    record(id, "Permis rendu", ("%d points"):format(Config.points_permis), agent(src))
    Notify(id, "LSPD", ("Permis rendu avec %d points"):format(Config.points_permis), "info")
    Notify(src, "Police", "Permis rendu", "info")
end)

local function send_casier(src, id)
    local list = json.decode(GetKvp(key(id)) or "[]")
    local lines = {}
    for i = 1, math.min(#list, 8) do
        local e = list[i]
        lines[i] = ("%s\t%s\t%s\t%s\t%s"):format(e.h, e.t, e.m, e.n or "", e.a or "")
    end
    TriggerClientEvent("metier:casier", src, id, GetPlayerName(id), points(id), Config.points_permis, table.concat(lines, "\n"))
end

RegisterNetEvent("metier:casier", function(src, id)
    id = tonumber(id)
    if not allowed(src) then
        Notify(src, "Police", "Réservé à la police en service", "info")
    elseif id and GetPlayerName(id) then
        send_casier(src, id)
    end
end)

RegisterNetEvent("metier:amende", function(src, id, n, motif)
    cmds.amende(src, { tostring(id), tostring(n), tostring(motif or "") })
end)

RegisterNetEvent("metier:arrestation", function(src, id, motif)
    cmds.arrestation(src, { tostring(id), tostring(motif or "") })
end)

RegisterNetEvent("metier:points", function(src, id, n, motif)
    cmds.points(src, { tostring(id), tostring(n), tostring(motif or "") })
    id = tonumber(id)
    if allowed(src) and id and GetPlayerName(id) then
        send_casier(src, id)
    end
end)
