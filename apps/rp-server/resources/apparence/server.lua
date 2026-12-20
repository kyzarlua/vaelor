local current = {}

local function key(id, name)
    return "app:" .. GetPlayerAccount(id) .. ":" .. name
end

local function clean(data)
    local out = {}
    for k, max in pairs(Config.cles) do
        local v = tonumber(type(data) == "table" and data[k])
        if v then
            out[k] = math.max(0, math.min(max - 1, math.floor(v)))
        end
    end
    return out
end

AddEventHandler("characterSelected", function(id, name)
    current[id] = name
    local raw = GetKvp(key(id, name))
    if raw then
        TriggerClientEvent("perso:apparence", id, json.decode(raw))
    end
end)

RegisterNetEvent("perso:apparence", function(src, data)
    local name = current[src]
    if not name or GetKvp(key(src, name)) then
        return
    end
    local look = clean(data)
    SetKvp(key(src, name), json.encode(look))
    TriggerClientEvent("perso:apparence", src, look)
end)

AddEventHandler("playerDropped", function(id)
    current[id] = nil
end)
