local natives = __natives
__natives = nil

local handlers, commands, threads, exported, net = {}, {}, {}, {}, {}
local cancelled = false

local function report(res, err)
    natives.log(("[%s] erreur : %s"):format(res, tostring(err)))
end

local function resume(t, ...)
    local ok, value = coroutine.resume(t.co, ...)
    if not ok then
        report(t.res, debug and debug.traceback(t.co, value) or value)
        return
    end
    if coroutine.status(t.co) == "dead" then
        t.result = value
        return
    end
    t.wake = natives.now() + (tonumber(value) or 0)
    threads[#threads + 1] = t
end

local function spawn(res, fn, ...)
    local t = { res = res, co = coroutine.create(fn) }
    resume(t, ...)
    return t
end

function Wait(ms)
    coroutine.yield(ms or 0)
end

function CancelEvent()
    cancelled = true
end

function TriggerEvent(name, ...)
    local list = handlers[name]
    if not list then
        return nil
    end
    local outer = cancelled
    cancelled = false
    local verdict
    for _, h in ipairs({ table.unpack(list) }) do
        local t = spawn(h.res, h.fn, ...)
        if verdict == nil and t.result ~= nil then
            verdict = t.result
        end
    end
    if cancelled then
        verdict = false
    end
    cancelled = outer
    return verdict
end

function GetPlayers()
    return natives.players()
end

local function field(id, key)
    local p = natives.player(tonumber(id) or -1)
    return p and p[key]
end

function GetPlayerName(id)
    return field(id, "name")
end

function GetPlayerAccount(id)
    return field(id, "account")
end

function GetPlayerRole(id)
    return field(id, "role")
end

function IsPlayerStaff(id)
    return id == 0 or field(id, "role") ~= nil
end

function IsPlayerAceAllowed(id, permission)
    if id == 0 then
        return true
    end
    local aces = natives.aces()
    if not aces then
        return IsPlayerStaff(id)
    end
    local role = field(id, "role") or "joueur"
    local allowed = false
    for _, ace in ipairs(aces) do
        local who, perm, mode = ace[1], ace[2], ace[3]
        local prefix = perm:match("^(.-)%*$")
        local hit = perm == permission or (prefix and permission:sub(1, #prefix) == prefix)
        if hit and (who == role or who == "*") then
            if mode == "deny" then
                return false
            end
            allowed = true
        end
    end
    return allowed
end

function GetPlayerCoords(id)
    local p = natives.player(tonumber(id) or -1)
    if not p then
        return nil
    end
    return p.x, p.y, p.z
end

function GetDistance(a, b)
    local ax, ay, az = GetPlayerCoords(a)
    local bx, by, bz = GetPlayerCoords(b)
    if not ax or not bx then
        return math.huge
    end
    return math.sqrt((ax - bx) ^ 2 + (ay - by) ^ 2 + (az - bz) ^ 2)
end

function GetPlayersNear(id, radius)
    local list = {}
    for _, other in ipairs(GetPlayers()) do
        if GetDistance(id, other) <= radius then
            list[#list + 1] = other
        end
    end
    return list
end

function NotifyNear(id, radius, title, text, kind)
    for _, other in ipairs(GetPlayersNear(id, radius)) do
        Notify(other, title, text, kind)
    end
end

function Notify(id, title, text, kind)
    natives.send(tonumber(id) or -1, kind or "info", tostring(title or ""), tostring(text or ""))
end

function DropPlayer(id, reason)
    natives.drop(tonumber(id) or -1, tostring(reason or "Expulsé"))
end

function TriggerClientEvent(name, id, ...)
    natives.client(tonumber(id) or -1, tostring(name), natives.json_encode(table.pack(...)))
end

function GetGameTimer()
    return natives.now()
end

function GetServerTime()
    return natives.clock()
end

json = { encode = natives.json_encode, decode = natives.json_decode }

function GetConvar(name, default)
    return natives.convar(tostring(name)) or default
end

function GetConvarInt(name, default)
    return math.tointeger(tonumber(natives.convar(tostring(name)))) or default
end

function SetConvar(name, value)
    natives.convar_set(tostring(name), tostring(value))
end

function __tick()
    if #threads == 0 then
        return
    end
    local now = natives.now()
    local list = threads
    threads = {}
    for _, t in ipairs(list) do
        if t.stopped then
        elseif t.wake <= now then
            resume(t)
        else
            threads[#threads + 1] = t
        end
    end
end

function __pending()
    return #threads > 0
end

function __command(source, name, raw)
    local c = commands[name:lower()]
    if not c then
        return false
    end
    if c.restricted and not IsPlayerAceAllowed(source, "command." .. name:lower()) then
        Notify(source, "Serveur", "Commande réservée au staff", "info")
        return true
    end
    local args = {}
    for w in raw:gmatch("%S+") do
        args[#args + 1] = w
    end
    spawn(c.res, c.fn, source, args, raw)
    return true
end

function __commands()
    local names = {}
    for name, c in pairs(commands) do
        names[#names + 1] = (c.restricted and "*" or "") .. name
    end
    table.sort(names)
    return table.concat(names, " ")
end

function __net(source, name, payload)
    if not net[name] then
        return
    end
    local ok, args = pcall(natives.json_decode, payload)
    if not ok or type(args) ~= "table" then
        args = {}
    end
    TriggerEvent(name, source, table.unpack(args))
end

function __stop(res)
    TriggerEvent("onResourceStop", res)
    for _, list in pairs(handlers) do
        for i = #list, 1, -1 do
            if list[i].res == res then
                table.remove(list, i)
            end
        end
    end
    for name, c in pairs(commands) do
        if c.res == res then
            commands[name] = nil
        end
    end
    for name, r in pairs(net) do
        if r == res then
            net[name] = nil
        end
    end
    for _, t in ipairs(threads) do
        if t.res == res then
            t.stopped = true
        end
    end
    exported[res] = nil
end

function __run(res, chunk)
    spawn(res, chunk)
end

function __env(res)
    exported[res] = {}
    local env = setmetatable({}, { __index = _G })
    env.RESOURCE = res
    env._G = env
    function env.GetCurrentResourceName()
        return res
    end
    function env.AddEventHandler(name, fn)
        local list = handlers[name] or {}
        handlers[name] = list
        list[#list + 1] = { res = res, fn = fn }
    end
    function env.RegisterNetEvent(name, fn)
        net[name] = res
        if fn then
            env.AddEventHandler(name, fn)
        end
    end
    function env.RegisterCommand(name, fn, restricted)
        commands[name:lower()] = { res = res, fn = fn, restricted = restricted }
    end
    function env.CreateThread(fn)
        spawn(res, fn)
    end
    function env.SetTimeout(ms, fn)
        spawn(res, function()
            Wait(ms)
            fn()
        end)
    end
    function env.print(...)
        local p = table.pack(...)
        for i = 1, p.n do
            p[i] = tostring(p[i])
        end
        natives.log(("[%s] %s"):format(res, table.concat(p, " ")))
    end
    function env.SetKvp(key, value)
        natives.kvp_set(res, tostring(key), value ~= nil and tostring(value) or nil)
    end
    function env.GetKvp(key)
        return natives.kvp_get(res, tostring(key))
    end
    function env.GetKvpKeys(prefix)
        return natives.kvp_keys(res, tostring(prefix or ""))
    end
    function env.LoadResourceFile(file)
        return natives.read(res, tostring(file))
    end
    function env.SaveResourceFile(file, text)
        return natives.write(res, tostring(file), tostring(text))
    end
    env.exports = setmetatable({}, {
        __call = function(_, name, fn)
            exported[res][name] = fn
        end,
        __index = function(_, other)
            local proxy = {}
            return setmetatable(proxy, {
                __index = function(_, name)
                    local fn = exported[other] and exported[other][name]
                    if not fn then
                        error(("export %s.%s introuvable"):format(other, name), 2)
                    end
                    return function(first, ...)
                        if first == proxy then
                            return fn(...)
                        end
                        return fn(first, ...)
                    end
                end,
            })
        end,
    })
    return env
end
