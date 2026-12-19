Config = {
    paie_minutes = 15,
    distance_facture = 5.0,
    metiers = {
        chomeur = { label = "Sans emploi", grades = { { label = "Citoyen", salaire = 50 } } },
        police = { label = "LSPD", urgence = true, grades = {
            { label = "Cadet", salaire = 300 }, { label = "Officier", salaire = 400 },
            { label = "Sergent", salaire = 500 }, { label = "Lieutenant", salaire = 650 },
            { label = "Capitaine", salaire = 800, patron = true } } },
        ems = { label = "EMS", urgence = true, grades = {
            { label = "Stagiaire", salaire = 300 }, { label = "Ambulancier", salaire = 400 },
            { label = "Médecin", salaire = 550 }, { label = "Chef de service", salaire = 750, patron = true } } },
        mecano = { label = "Mécanicien", grades = {
            { label = "Apprenti", salaire = 200 }, { label = "Mécanicien", salaire = 300 },
            { label = "Chef d'atelier", salaire = 450, patron = true } } },
        taxi = { label = "Taxi", grades = {
            { label = "Chauffeur", salaire = 200 }, { label = "Gérant", salaire = 400, patron = true } } },
        journaliste = { label = "Weazel News", grades = {
            { label = "Reporter", salaire = 250 }, { label = "Rédacteur en chef", salaire = 450, patron = true } } },
        avocat = { label = "Cabinet d'avocats", grades = {
            { label = "Avocat", salaire = 350 }, { label = "Associé", salaire = 600, patron = true } } },
    },
}
