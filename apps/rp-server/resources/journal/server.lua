local function charger()
    return json.decode(GetKvp("journal") or "[]") or {}
end

AddEventHandler("chatMessage", function(id, name, message)
    local commande = message:match("^/(%S+)")
    if not commande or Config.ignorer[commande:lower()] then
        return
    end
    if not (Config.tousLesJoueurs or IsPlayerStaff(id)) then
        return
    end
    local ligne = ("%s %s [%s] %s"):format(os.date("%d/%m %H:%M"), name, GetPlayerAccount(id) or "?", message)
    print(ligne)
    local liste = charger()
    liste[#liste + 1] = ligne
    while #liste > Config.taille do
        table.remove(liste, 1)
    end
    SetKvp("journal", json.encode(liste))
end)

RegisterCommand("journal", function(src, args)
    local filtre = args[1] and args[1]:lower()
    local liste, trouves = charger(), {}
    for i = #liste, 1, -1 do
        if not filtre or liste[i]:lower():find(filtre, 1, true) then
            trouves[#trouves + 1] = liste[i]
            if #trouves >= Config.affiche then
                break
            end
        end
    end
    if #trouves == 0 then
        Notify(src, "Journal", filtre and ("Aucune action pour « %s »"):format(filtre) or "Aucune action enregistrée", "staff")
        return
    end
    for i = #trouves, 1, -1 do
        Notify(src, "Journal", trouves[i], "staff")
    end
end, true)
