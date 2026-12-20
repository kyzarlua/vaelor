local reports = {}
local next_report = 1

local function staff_online()
    local list = {}
    for _, id in ipairs(GetPlayers()) do
        if IsPlayerStaff(id) then
            list[#list + 1] = id
        end
    end
    return list
end

local function to_staff(title, text)
    for _, id in ipairs(staff_online()) do
        Notify(id, title, text, "staff")
    end
    print(title .. " : " .. text)
end

local function who(src)
    return src == 0 and "console" or GetPlayerName(src)
end

RegisterCommand("report", function(src, args, raw)
    if raw == "" then
        Notify(src, "Report", "Usage : /report <message>", "info")
        return
    end
    local n = next_report
    next_report = n + 1
    reports[n] = { id = src, nom = GetPlayerName(src), message = raw }
    to_staff("Report #" .. n, ("[%d] %s : %s"):format(src, GetPlayerName(src), raw))
    Notify(src, "Report", ("Report #%d envoyé (%d staff en ligne)"):format(n, #staff_online()), "info")
end)

RegisterCommand("reports", function(src)
    local any = false
    for n, r in pairs(reports) do
        any = true
        Notify(src, "Report #" .. n, ("[%d] %s : %s"):format(r.id, r.nom, r.message), "staff")
    end
    if not any then
        Notify(src, "Staff", "Aucun report ouvert", "staff")
    end
end, true)

RegisterCommand("reponse", function(src, args)
    local n = tonumber(args[1])
    local r = n and reports[n]
    local text = table.concat(args, " ", 2)
    if not r or text == "" then
        Notify(src, "Staff", "Usage : /reponse <n> <message>", "staff")
        return
    end
    Notify(r.id, "Staff (" .. who(src) .. ")", text, "staff")
    to_staff("Report #" .. n, who(src) .. " répond : " .. text)
end, true)

RegisterCommand("fermer", function(src, args)
    local n = tonumber(args[1])
    if not n or not reports[n] then
        Notify(src, "Staff", "Usage : /fermer <n>", "staff")
        return
    end
    Notify(reports[n].id, "Report", ("Ton report #%d a été traité"):format(n), "info")
    reports[n] = nil
    to_staff("Report #" .. n, "fermé par " .. who(src))
end, true)

RegisterCommand("sc", function(src, args, raw)
    if raw ~= "" then
        to_staff("Staff chat", who(src) .. " : " .. raw)
    end
end, true)

local function warns_key(id)
    return "warns:" .. GetPlayerAccount(id)
end

RegisterCommand("warn", function(src, args)
    local target = tonumber(args[1])
    local reason = table.concat(args, " ", 2)
    if not target or not GetPlayerName(target) or reason == "" then
        Notify(src, "Staff", "Usage : /warn <id> <raison>", "staff")
        return
    end
    local list = json.decode(GetKvp(warns_key(target)) or "[]")
    list[#list + 1] = { raison = reason, par = who(src), date = GetServerTime() }
    SetKvp(warns_key(target), json.encode(list))
    Notify(target, "Avertissement", ("%s (%d/%d)"):format(reason, #list, Config.warns_avant_kick), "staff")
    to_staff("Warn", ("%s averti par %s : %s (%d)"):format(GetPlayerName(target), who(src), reason, #list))
    if #list % Config.warns_avant_kick == 0 then
        DropPlayer(target, "Trop d'avertissements : " .. reason)
    end
end, true)

RegisterCommand("warns", function(src, args)
    local target = tonumber(args[1])
    if not target or not GetPlayerName(target) then
        Notify(src, "Staff", "Usage : /warns <id>", "staff")
        return
    end
    local list = json.decode(GetKvp(warns_key(target)) or "[]")
    Notify(src, "Warns " .. GetPlayerName(target), #list .. " avertissement(s)", "staff")
    for i, w in ipairs(list) do
        Notify(src, "Warn " .. i, ("%s (par %s)"):format(w.raison, w.par), "staff")
    end
end, true)

RegisterCommand("joueurs", function(src)
    local parts = {}
    for _, id in ipairs(GetPlayers()) do
        local role = GetPlayerRole(id)
        parts[#parts + 1] = ("[%d] %s (%s)%s"):format(id, GetPlayerName(id), GetPlayerAccount(id), role and (" " .. role) or "")
    end
    Notify(src, ("Joueurs (%d)"):format(#parts), #parts > 0 and table.concat(parts, ", ") or "personne", "staff")
end, true)

RegisterCommand("pos", function(src, args)
    local target = tonumber(args[1]) or src
    local x, y, z = GetPlayerCoords(target)
    if not x then
        Notify(src, "Staff", "Usage : /pos [id]", "staff")
        return
    end
    Notify(src, "Position " .. (GetPlayerName(target) or target), ("%.1f %.1f %.1f"):format(x, y, z), "staff")
end, true)

AddEventHandler("playerDropped", function(id)
    for n, r in pairs(reports) do
        if r.id == id then
            reports[n] = nil
        end
    end
end)

local frozen = {}

local function parse_duration(word)
    if not word then
        return nil
    end
    if word:lower() == "perm" then
        return 0
    end
    local n, unit = word:match("^(%d+)([mhj])$")
    if not n then
        return nil
    end
    return tonumber(n) * ({ m = 60, h = 3600, j = 86400 })[unit]
end

local function find_account(arg)
    local id = tonumber(arg)
    if id then
        return GetPlayerAccount(id), id
    end
    return arg, nil
end

RegisterCommand("kick", function(src, args)
    local target = tonumber(args[1])
    local reason = table.concat(args, " ", 2)
    if not target or not GetPlayerName(target) then
        Notify(src, "Staff", "Usage : /kick <id> [raison]", "staff")
        return
    end
    if reason == "" then
        reason = "aucune raison"
    end
    to_staff("Kick", ("%s expulsé par %s : %s"):format(GetPlayerName(target), who(src), reason))
    DropPlayer(target, "Expulsé : " .. reason)
end, true)

RegisterCommand("ban", function(src, args)
    local account, target = find_account(args[1])
    local seconds = parse_duration(args[2])
    local reason = table.concat(args, " ", 3)
    if not account or not seconds then
        Notify(src, "Staff", "Usage : /ban <id|compte> <30m|2h|3j|perm> <raison>", "staff")
        return
    end
    if reason == "" then
        reason = "aucune raison"
    end
    SetKvp("ban:" .. account, json.encode({
        jusqua = seconds > 0 and os.time() + seconds or 0,
        raison = reason,
        par = who(src),
    }))
    to_staff("Ban", ("%s banni par %s (%s) : %s"):format(account, who(src), args[2], reason))
    if target then
        DropPlayer(target, "Banni : " .. reason)
    end
end, true)

RegisterCommand("unban", function(src, args)
    local account = args[1]
    if not account or not GetKvp("ban:" .. account) then
        Notify(src, "Staff", "Usage : /unban <compte> (aucun ban trouvé)", "staff")
        return
    end
    SetKvp("ban:" .. account, nil)
    to_staff("Unban", ("%s débanni par %s"):format(account, who(src)))
end, true)

AddEventHandler("playerConnecting", function(account)
    local raw = GetKvp("ban:" .. account)
    local ban = raw and json.decode(raw)
    if not ban then
        return
    end
    if ban.jusqua == 0 then
        return "Banni définitivement : " .. ban.raison
    end
    local reste = ban.jusqua - os.time()
    if reste > 0 then
        return ("Banni encore %d h : %s"):format(math.ceil(reste / 3600), ban.raison)
    end
    SetKvp("ban:" .. account, nil)
end)

RegisterCommand("goto", function(src, args)
    local target = tonumber(args[1])
    local x, y, z = GetPlayerCoords(target)
    if src == 0 or not x then
        Notify(src, "Staff", "Usage : /goto <id>", "staff")
        return
    end
    TriggerClientEvent("admin:tp", src, x, y, z)
    Notify(src, "Staff", "Téléportation vers " .. GetPlayerName(target), "staff")
end, true)

RegisterCommand("bring", function(src, args)
    local target = tonumber(args[1])
    local x, y, z = GetPlayerCoords(src)
    if src == 0 or not target or not GetPlayerName(target) or not x then
        Notify(src, "Staff", "Usage : /bring <id>", "staff")
        return
    end
    TriggerClientEvent("admin:tp", target, x, y, z)
    Notify(src, "Staff", GetPlayerName(target) .. " amené", "staff")
end, true)

RegisterCommand("freeze", function(src, args)
    local target = tonumber(args[1])
    if not target or not GetPlayerName(target) then
        Notify(src, "Staff", "Usage : /freeze <id>", "staff")
        return
    end
    frozen[target] = not frozen[target] or nil
    TriggerClientEvent("admin:freeze", target, frozen[target] == true)
    to_staff("Freeze", ("%s %s par %s"):format(GetPlayerName(target), frozen[target] and "gelé" or "libéré", who(src)))
end, true)
