local function has_phone(id)
    return exports.inventaire.getCount(id, Config.objet) > 0
end

local function number(id)
    local account = GetPlayerAccount(id)
    if not account then
        return nil
    end
    local key = "num:" .. account .. ":" .. GetPlayerName(id)
    local n = GetKvp(key)
    if not n then
        repeat
            n = ("555-%04d"):format(math.random(0, 9999))
        until not GetKvp("owner:" .. n)
        SetKvp(key, n)
        SetKvp("owner:" .. n, account .. ":" .. GetPlayerName(id))
    end
    return n
end

local function find(n)
    local who = GetKvp("owner:" .. n)
    for _, id in ipairs(GetPlayers()) do
        if who == GetPlayerAccount(id) .. ":" .. GetPlayerName(id) then
            return id
        end
    end
    return nil
end

AddEventHandler("characterSelected", function(id)
    number(id)
end)

RegisterCommand("numero", function(src)
    if not has_phone(src) then
        Notify(src, "Téléphone", "Tu n'as pas de téléphone", "info")
        return
    end
    Notify(src, "Téléphone", "Ton numéro : " .. number(src), "info")
end)

RegisterCommand("sms", function(src, args)
    local to, text = args[1], table.concat(args, " ", 2)
    if not has_phone(src) then
        Notify(src, "Téléphone", "Tu n'as pas de téléphone", "info")
        return
    end
    if not to or text == "" then
        Notify(src, "Téléphone", "Usage : /sms <numéro> <message>", "info")
        return
    end
    local target = find(to)
    if not target or not has_phone(target) then
        Notify(src, "Téléphone", "Numéro injoignable", "info")
        return
    end
    Notify(target, "SMS " .. number(src), text, "mp")
    Notify(src, "SMS → " .. to, text, "info")
    for _, id in ipairs(GetPlayersNear(src, 3.0)) do
        if id ~= src then
            Notify(id, "* " .. GetPlayerName(src), "pianote sur son téléphone", "me")
        end
    end
end)

RegisterCommand("annuaire", function(src)
    if not has_phone(src) then
        Notify(src, "Téléphone", "Tu n'as pas de téléphone", "info")
        return
    end
    local parts = {}
    for _, id in ipairs(GetPlayers()) do
        if has_phone(id) then
            parts[#parts + 1] = GetPlayerName(id) .. " " .. number(id)
        end
    end
    Notify(src, "Annuaire", table.concat(parts, ", "), "info")
end)
