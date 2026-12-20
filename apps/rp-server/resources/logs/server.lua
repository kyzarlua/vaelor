local suivies = {
    payer = "argent", donnerargent = "argent", virement = "argent", virementrib = "argent",
    acheter = "achat", acheterveh = "achat", acheterpropriete = "achat", vendrepropriete = "achat",
    kick = "admin", ban = "admin", unban = "admin", warn = "admin", ["goto"] = "admin", bring = "admin",
    freeze = "admin", wl = "admin",
}

local function write(line)
    local file = "donnees/logs-" .. os.date("%Y-%m-%d") .. ".txt"
    local old = LoadResourceFile(file) or ""
    if not SaveResourceFile(file, old .. line .. "\n") then
        local key = "logs:" .. os.date("%Y-%m-%d")
        SetKvp(key, (GetKvp(key) or "") .. line .. "\n")
    end
end

function Log(categorie, texte)
    write(("%s [%s] %s"):format(os.date("%H:%M:%S"), categorie, texte))
end

exports("Log", Log)

AddEventHandler("playerConnecting", function(account, ip)
    Log("connexion", ("%s (%s)"):format(account, ip))
end)

AddEventHandler("characterSelected", function(id, name)
    Log("connexion", ("[%d] %s joue %s"):format(id, GetPlayerAccount(id) or "?", name))
end)

AddEventHandler("playerDropped", function(id, account, character)
    Log("deconnexion", ("[%d] %s (%s)"):format(id, account or "?", character or "-"))
end)

AddEventHandler("playerDied", function(id, killer)
    Log("mort", ("[%d] %s tué par %s"):format(id, GetPlayerName(id) or "?", tostring(killer or "inconnu")))
end)

AddEventHandler("chatMessage", function(id, name, message)
    local commande = message:match("^/(%S+)")
    local categorie = commande and suivies[commande:lower()]
    if categorie then
        Log(categorie, ("[%d] %s : %s"):format(id, name, message))
    end
end)
