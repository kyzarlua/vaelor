local active = {}

local function key(id)
    return "besoins:" .. GetPlayerAccount(id) .. ":" .. GetPlayerName(id)
end

local function get(id)
    local faim, soif = (GetKvp(key(id)) or "100 100"):match("(%d+) (%d+)")
    return { faim = tonumber(faim), soif = tonumber(soif) }
end

local function set(id, t)
    SetKvp(key(id), ("%d %d"):format(t.faim, t.soif))
end

local function show(id)
    local t = get(id)
    Notify(id, "Besoins", ("Faim : %d %%   Soif : %d %%"):format(t.faim, t.soif), "info")
end

AddEventHandler("characterSelected", function(id)
    active[id] = true
end)

AddEventHandler("playerDropped", function(id)
    active[id] = nil
end)

AddEventHandler("itemUsed", function(id, name)
    local effet = Config.effets[name]
    if not effet or not active[id] then
        return
    end
    local t = get(id)
    t.faim = math.min(100, t.faim + (effet.faim or 0))
    t.soif = math.min(100, t.soif + (effet.soif or 0))
    set(id, t)
    show(id)
end)

CreateThread(function()
    while true do
        Wait(Config.minutes * 60000)
        for id in pairs(active) do
            local t = get(id)
            for _, besoin in ipairs({ "faim", "soif" }) do
                local before = t[besoin]
                t[besoin] = math.max(0, before - Config.perte[besoin])
                if t[besoin] == 0 and before > 0 then
                    Notify(id, "Besoins", besoin == "faim" and "Tu meurs de faim, mange quelque chose" or "Tu meurs de soif, bois quelque chose", "info")
                elseif t[besoin] <= Config.alerte and before > Config.alerte then
                    Notify(id, "Besoins", besoin == "faim" and "Tu commences à avoir faim" or "Tu commences à avoir soif", "info")
                end
            end
            set(id, t)
        end
    end
end)

RegisterCommand("besoins", function(src)
    if active[src] then
        show(src)
    end
end)
