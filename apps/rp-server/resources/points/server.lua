local points = {}
local index = {}

local function add(p)
    if index[p.id] then
        points[index[p.id]] = p
    else
        points[#points + 1] = p
        index[p.id] = #points
    end
end

for _, p in ipairs(Config.points) do
    add(p)
end

local function serialise()
    local lignes = {}
    for _, p in ipairs(points) do
        lignes[#lignes + 1] = table.concat({ p.id, p.label, p.x, p.y, p.z, p.rayon }, "\t")
    end
    return table.concat(lignes, "\n")
end

exports("AddPoint", function(p)
    add(p)
    TriggerClientEvent("points:liste", -1, serialise())
end)

AddEventHandler("characterSelected", function(id)
    TriggerClientEvent("points:liste", id, serialise())
end)

RegisterNetEvent("points:utiliser", function(src, id)
    local p = points[index[tostring(id)]]
    if not p then
        return
    end
    local x, y, z = GetPlayerCoords(src)
    if math.sqrt((p.x - x) ^ 2 + (p.y - y) ^ 2 + (p.z - z) ^ 2) > p.rayon + 2.0 then
        return
    end
    TriggerEvent(p.event, src)
end)
