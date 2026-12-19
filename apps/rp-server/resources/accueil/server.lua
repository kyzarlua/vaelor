local aide = {
    { "Parler", "/me /do /ooc /mp <id> /r /radio /des /pub /twt" },
    { "Argent", "/argent /payer /virement /depot /retrait /releve" },
    { "Métier", "/metier /service /urgence /facture /factures /payerfacture /societe /recruter /virer" },
    { "Inventaire", "/inv /utiliser /donner /jeter /acheter /fouiller" },
    { "Véhicules", "/concession /acheterveh /vehicules /cles /cederveh /plaque" },
    { "Logement", "/immo /acheterpropriete /vendrepropriete /proprietes /clesmaison /coffre" },
    { "Téléphone", "/numero /sms /annuaire" },
    { "Divers", "/profil /bio /report /event /heure" },
}

AddEventHandler("characterSelected", function(id, name)
    SetTimeout(4000, function()
        Notify(id, Config.titre, ("%s, %s"):format(name, Config.message), "event")
    end)
end)

RegisterCommand("aide", function(src)
    for _, line in ipairs(aide) do
        Notify(src, line[1], line[2], "info")
    end
    if IsPlayerStaff(src) then
        Notify(src, "Staff", "/reports /reponse /fermer /sc /warn /warns /joueurs /pos /setjob /donnerargent /retirerargent /donnerobjet /donnerveh /supprveh /atm /boutique /concession add /propriete /kick /ban /unban /wl", "staff")
    end
end)
