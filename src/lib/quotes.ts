// Break-screen messages. Friendly, a bit cheeky, always kind.
// `{name}` is the user's first name; when no name is set it is removed along
// with the space or comma before it, so write "Hey {name}, …" or "…, {name}."
// `day` lines show during the day, `evening` lines from 6 pm to close the day.
// Contributions welcome: keep them short (one or two lines on screen).

import { withName, type Lang } from "./i18n";

interface Quotes {
  day: string[];
  evening: string[];
}

const fr: Quotes = {
  day: [
    "Hé {name}, c'est l'heure de faire une pause.",
    "Hé {name}, je ne t'ai pas oublié : prends soin de toi aussi.",
    "Hé {name}, tu n'es pas un robot. Repose-toi un peu.",
    "Hé {name}, il n'y a pas de baby-foot ici ? Va te dégourdir les jambes.",
    "Hé {name}, tu ne prends pas de café, toi ?",
    "Ton code compilera encore dans 5 minutes, {name}. Promis.",
    "Pause, {name}. Même les serveurs ont droit à une maintenance.",
    "Lève-toi, {name}. Ta chaise a besoin de souffler elle aussi.",
    "Hé {name}, tes yeux réclament un peu d'horizon.",
    "Le bug sera toujours là après la pause, {name}. Toi, tu seras plus frais.",
    "Un verre d'eau, {name} ? Ton cerveau, c'est 75 % d'eau.",
    "Étire-toi, {name}. Ton dos t'enverra une carte de remerciement.",
    "Hé {name}, regarde par la fenêtre : il y a un monde dehors.",
    "Les meilleures idées arrivent loin de l'écran, {name}.",
    "Ctrl + S sur toi-même, {name}. Sauvegarde ton énergie.",
    "Hé {name}, ferme les yeux 20 secondes. Personne ne te juge.",
    "Va marcher un peu, {name}. Les problèmes se résolvent mieux debout.",
    "Respire, {name}. Tout ne doit pas être fini dans l'heure.",
    "Hé {name}, ton écran ne va pas s'envoler. Tu peux le laisser seul.",
    "Une pause maintenant, c'est une heure plus efficace après, {name}.",
    "Hé {name}, souris à quelqu'un. Ou au chat. Ça compte aussi.",
    "Tes épaules sont près de tes oreilles, {name}. Relâche.",
    "Hé {name}, le café ne va pas se faire tout seul.",
    "Même Superman enlève sa cape de temps en temps, {name}.",
    "Pause obligatoire, {name}. C'est la bulle qui l'a dit.",
    "Hé {name}, va voir si la machine à café va bien.",
    "Ta productivité te remercie d'avance, {name}.",
    "Hé {name}, tu travailles bien. Tu mérites ces quelques minutes.",
    "Recharge les batteries, {name}. Pas celles du portable, les tiennes.",
    "Hé {name}, bois, bouge, respire. Dans cet ordre ou pas.",
  ],
  evening: [
    "À chaque jour suffit sa peine, {name}. La journée est finie.",
    "Hé {name}, il est tard. Le reste attendra demain.",
    "Belle journée de travail, {name}. Maintenant, déconnecte.",
    "Ferme l'ordinateur, {name}. Ta soirée t'attend.",
    "Hé {name}, demain est un autre jour, avec d'autres tâches.",
    "Tu as assez donné aujourd'hui, {name}. Repose-toi.",
    "Le soir, c'est pour vivre, {name}. Pas pour coder.",
    "Hé {name}, les écrans aussi aiment dormir tôt.",
  ],
};

const en: Quotes = {
  day: [
    "Hey {name}, it's time for a break.",
    "Hey {name}, I haven't forgotten you: take care of yourself too.",
    "Hey {name}, you're not a robot. Get some rest.",
    "Hey {name}, no table football around here? Go stretch your legs.",
    "Hey {name}, not having a coffee?",
    "Your code will still compile in 5 minutes, {name}. Promise.",
    "Break time, {name}. Even servers get maintenance windows.",
    "Stand up, {name}. Your chair needs a breather too.",
    "Hey {name}, your eyes are asking for a bit of horizon.",
    "The bug will still be there after the break, {name}. You'll be fresher.",
    "A glass of water, {name}? Your brain is 75% water.",
    "Stretch, {name}. Your back will send you a thank-you card.",
    "Hey {name}, look out the window: there's a whole world out there.",
    "The best ideas show up away from the screen, {name}.",
    "Ctrl + S on yourself, {name}. Save your energy.",
    "Hey {name}, close your eyes for 20 seconds. Nobody's judging.",
    "Take a short walk, {name}. Problems solve better on your feet.",
    "Breathe, {name}. Not everything has to be done within the hour.",
    "Hey {name}, your screen won't fly away. You can leave it alone.",
    "A break now means a sharper hour later, {name}.",
    "Hey {name}, smile at someone. Or at the cat. It counts.",
    "Your shoulders are up by your ears, {name}. Let them drop.",
    "Hey {name}, that coffee won't make itself.",
    "Even Superman takes the cape off sometimes, {name}.",
    "Mandatory break, {name}. The bubble said so.",
    "Hey {name}, go check on the coffee machine.",
    "Your productivity thanks you in advance, {name}.",
    "Hey {name}, you're doing great. You've earned these few minutes.",
    "Recharge, {name}. Not your laptop, you.",
    "Hey {name}: drink, move, breathe. In any order.",
  ],
  evening: [
    "Sufficient unto the day, {name}. The day is done.",
    "Hey {name}, it's late. The rest can wait until tomorrow.",
    "Good day's work, {name}. Now log off.",
    "Close the laptop, {name}. Your evening is waiting.",
    "Hey {name}, tomorrow is another day, with other tasks.",
    "You've given enough today, {name}. Rest.",
    "Evenings are for living, {name}. Not for coding.",
    "Hey {name}, screens like an early night too.",
  ],
};

const tr: Quotes = {
  day: [
    "Hey {name}, mola zamanı.",
    "Hey {name}, seni unutmadım: kendine de iyi bak.",
    "Hey {name}, robot değilsin. Biraz dinlen.",
    "Hey {name}, burada langırt yok mu? Git biraz bacaklarını aç.",
    "Hey {name}, sen kahve içmiyor musun?",
    "Kodun 5 dakika sonra da derlenir, {name}. Söz.",
    "Mola, {name}. Sunucuların bile bakım zamanı var.",
    "Kalk, {name}. Sandalyenin de nefes alması lazım.",
    "Hey {name}, gözlerin biraz ufuk istiyor.",
    "Hata moladan sonra da orada olacak, {name}. Sen daha zinde olacaksın.",
    "Bir bardak su, {name}? Beynin %75 su.",
    "Esne, {name}. Sırtın sana teşekkür kartı yollayacak.",
    "Hey {name}, pencereden bak: dışarıda koca bir dünya var.",
    "En iyi fikirler ekrandan uzakta gelir, {name}.",
    "Kendine Ctrl + S yap, {name}. Enerjini kaydet.",
    "Hey {name}, 20 saniye gözlerini kapat. Kimse yargılamıyor.",
    "Biraz yürü, {name}. Sorunlar ayaktayken daha iyi çözülür.",
    "Nefes al, {name}. Her şeyin bir saatte bitmesi gerekmiyor.",
    "Hey {name}, ekranın uçup gitmeyecek. Onu biraz yalnız bırakabilirsin.",
    "Şimdi bir mola, sonra daha verimli bir saat demek, {name}.",
    "Hey {name}, birine gülümse. Ya da kediye. O da sayılır.",
    "Omuzların kulaklarına yapışmış, {name}. Gevşet.",
    "Hey {name}, o çay kendi kendine demlenmez.",
    "Süpermen bile ara sıra pelerinini çıkarır, {name}.",
    "Zorunlu mola, {name}. Baloncuk öyle dedi.",
    "Hey {name}, git bir bak, kahve makinesi iyi mi?",
    "Verimliliğin şimdiden teşekkür ediyor, {name}.",
    "Hey {name}, harika iş çıkarıyorsun. Bu birkaç dakikayı hak ettin.",
    "Şarj ol, {name}. Bilgisayarın değil, sen.",
    "Hey {name}: su iç, hareket et, nefes al. Sıra fark etmez.",
  ],
  evening: [
    "Her günün derdi kendine yeter, {name}. Gün bitti.",
    "Hey {name}, geç oldu. Gerisi yarını bekleyebilir.",
    "Güzel bir iş günüydü, {name}. Şimdi bağlantıyı kes.",
    "Bilgisayarı kapat, {name}. Akşamın seni bekliyor.",
    "Hey {name}, yarın başka bir gün, başka görevlerle.",
    "Bugün yeterince verdin, {name}. Dinlen.",
    "Akşamlar yaşamak içindir, {name}. Kod yazmak için değil.",
    "Hey {name}, ekranlar da erken yatmayı sever.",
  ],
};

const de: Quotes = {
  day: [
    "Hey {name}, Zeit für eine Pause.",
    "Hey {name}, ich hab dich nicht vergessen: Pass auch auf dich auf.",
    "Hey {name}, du bist kein Roboter. Ruh dich ein bisschen aus.",
    "Hey {name}, gibt's hier keinen Kicker? Vertritt dir die Beine.",
    "Hey {name}, trinkst du gar keinen Kaffee?",
    "Dein Code kompiliert in 5 Minuten immer noch, {name}. Versprochen.",
    "Pause, {name}. Sogar Server haben Wartungsfenster.",
    "Steh auf, {name}. Dein Stuhl braucht auch mal Luft.",
    "Hey {name}, deine Augen wünschen sich ein bisschen Horizont.",
    "Der Bug ist nach der Pause noch da, {name}. Du bist dann frischer.",
    "Ein Glas Wasser, {name}? Dein Gehirn besteht zu 75 % aus Wasser.",
    "Streck dich, {name}. Dein Rücken schickt dir eine Dankeskarte.",
    "Hey {name}, schau aus dem Fenster: Da draußen ist eine ganze Welt.",
    "Die besten Ideen kommen weg vom Bildschirm, {name}.",
    "Strg + S für dich selbst, {name}. Speicher deine Energie.",
    "Hey {name}, schließ 20 Sekunden die Augen. Keiner schaut.",
    "Geh ein paar Schritte, {name}. Im Stehen löst man Probleme besser.",
    "Atme, {name}. Nicht alles muss in dieser Stunde fertig werden.",
    "Hey {name}, dein Bildschirm läuft nicht weg. Du darfst ihn allein lassen.",
    "Jetzt eine Pause heißt nachher eine bessere Stunde, {name}.",
    "Hey {name}, lächle jemanden an. Oder die Katze. Zählt auch.",
    "Deine Schultern hängen an den Ohren, {name}. Locker lassen.",
    "Hey {name}, der Kaffee kocht sich nicht von allein.",
    "Sogar Superman legt mal den Umhang ab, {name}.",
    "Pflichtpause, {name}. Die Blase hat's gesagt.",
    "Hey {name}, schau mal nach, ob die Kaffeemaschine okay ist.",
    "Deine Produktivität dankt dir schon jetzt, {name}.",
    "Hey {name}, du machst das super. Diese paar Minuten hast du dir verdient.",
    "Lade auf, {name}. Nicht den Laptop, dich.",
    "Hey {name}: trinken, bewegen, atmen. Reihenfolge egal.",
  ],
  evening: [
    "Jeder Tag hat seine eigene Plage, {name}. Der Tag ist vorbei.",
    "Hey {name}, es ist spät. Der Rest kann bis morgen warten.",
    "Guter Arbeitstag, {name}. Jetzt abschalten.",
    "Klapp den Laptop zu, {name}. Dein Abend wartet.",
    "Hey {name}, morgen ist ein neuer Tag, mit neuen Aufgaben.",
    "Du hast heute genug gegeben, {name}. Ruh dich aus.",
    "Abende sind zum Leben da, {name}. Nicht zum Coden.",
    "Hey {name}, auch Bildschirme gehen gern früh schlafen.",
  ],
};

const es: Quotes = {
  day: [
    "Oye {name}, es hora de un descanso.",
    "Oye {name}, no me he olvidado de ti: cuídate tú también.",
    "Oye {name}, no eres un robot. Descansa un poco.",
    "Oye {name}, ¿no hay futbolín por aquí? Ve a estirar las piernas.",
    "Oye {name}, ¿tú no te tomas un café?",
    "Tu código seguirá compilando dentro de 5 minutos, {name}. Prometido.",
    "Pausa, {name}. Hasta los servidores tienen mantenimiento.",
    "Levántate, {name}. Tu silla también necesita respirar.",
    "Oye {name}, tus ojos piden un poco de horizonte.",
    "El bug seguirá ahí después del descanso, {name}. Tú estarás más fresco.",
    "¿Un vaso de agua, {name}? Tu cerebro es 75 % agua.",
    "Estírate, {name}. Tu espalda te mandará una tarjeta de agradecimiento.",
    "Oye {name}, mira por la ventana: hay todo un mundo ahí fuera.",
    "Las mejores ideas llegan lejos de la pantalla, {name}.",
    "Ctrl + S a ti mismo, {name}. Guarda tu energía.",
    "Oye {name}, cierra los ojos 20 segundos. Nadie te juzga.",
    "Camina un poco, {name}. Los problemas se resuelven mejor de pie.",
    "Respira, {name}. No todo tiene que estar listo en esta hora.",
    "Oye {name}, tu pantalla no se va a escapar. Puedes dejarla sola.",
    "Un descanso ahora es una hora más productiva después, {name}.",
    "Oye {name}, sonríe a alguien. O al gato. También cuenta.",
    "Tienes los hombros pegados a las orejas, {name}. Suéltalos.",
    "Oye {name}, ese café no se va a hacer solo.",
    "Hasta Superman se quita la capa de vez en cuando, {name}.",
    "Descanso obligatorio, {name}. Lo dice la burbuja.",
    "Oye {name}, ve a ver si la cafetera está bien.",
    "Tu productividad te lo agradece de antemano, {name}.",
    "Oye {name}, lo estás haciendo genial. Te mereces estos minutos.",
    "Recarga, {name}. No el portátil, tú.",
    "Oye {name}: bebe, muévete, respira. En el orden que quieras.",
  ],
  evening: [
    "A cada día le basta su propio afán, {name}. El día ha terminado.",
    "Oye {name}, es tarde. Lo demás puede esperar a mañana.",
    "Buen día de trabajo, {name}. Ahora desconecta.",
    "Cierra el portátil, {name}. Tu tarde te espera.",
    "Oye {name}, mañana será otro día, con otras tareas.",
    "Ya has dado bastante hoy, {name}. Descansa.",
    "Las tardes son para vivir, {name}. No para programar.",
    "Oye {name}, a las pantallas también les gusta dormir temprano.",
  ],
};

export const QUOTES: Record<Lang, Quotes> = { en, fr, tr, de, es };

/**
 * Shown instead of the usual line when several breaks in a row were cut
 * short. `{n}` is how many. Kind, never guilt-tripping.
 */
export const NUDGES: Record<Lang, string[]> = {
  en: [
    "Hey {name}, that's {n} breaks skipped in a row. Why don't you like breaks?",
    "Hey {name}, {n} breaks skipped. What's stopping you? Five minutes, that's all.",
    "Still not tempted, {name}? {n} breaks skipped. Your back would love this one.",
    "Hey {name}, a rested mind fixes bugs faster. Give this one a try.",
    "Let's make a deal, {name}: take this one, then go full speed.",
    "Hey {name}, your eyes have been asking for a break for {n} rounds now.",
  ],
  fr: [
    "Hé {name}, ça fait {n} pauses que tu sautes. Pourquoi tu n'aimes pas les pauses ?",
    "Hé {name}, {n} pauses ignorées. Qu'est-ce qui t'en empêche ? Cinq minutes, c'est tout.",
    "Toujours pas tenté, {name} ? {n} pauses sautées. Ton dos aimerait bien celle-ci.",
    "Hé {name}, un esprit reposé corrige les bugs plus vite. Essaie celle-ci.",
    "On fait un deal, {name} : tu prends celle-là, et après tu repars à fond.",
    "Hé {name}, tes yeux réclament une pause depuis {n} rounds.",
  ],
  tr: [
    "Hey {name}, art arda {n} molayı atladın. Molaları neden sevmiyorsun?",
    "Hey {name}, {n} mola atlandı. Seni ne durduruyor? Sadece beş dakika.",
    "Hâlâ ikna olmadın mı, {name}? {n} mola atlandı. Sırtın bu molayı çok isterdi.",
    "Hey {name}, dinlenmiş bir zihin hataları daha hızlı çözer. Bunu bir dene.",
    "Anlaşalım mı, {name}? Bu molayı ver, sonra tam gaz devam et.",
    "Hey {name}, gözlerin {n} turdur mola istiyor.",
  ],
  de: [
    "Hey {name}, das sind {n} übersprungene Pausen am Stück. Warum magst du keine Pausen?",
    "Hey {name}, {n} Pausen ausgelassen. Was hält dich ab? Nur fünf Minuten.",
    "Immer noch nicht überzeugt, {name}? {n} Pausen übersprungen. Dein Rücken hätte diese gern.",
    "Hey {name}, ein ausgeruhter Kopf findet Bugs schneller. Probier diese mal.",
    "Deal, {name}? Diese Pause machen, danach volle Kraft voraus.",
    "Hey {name}, deine Augen wollen seit {n} Runden eine Pause.",
  ],
  es: [
    "Oye {name}, llevas {n} pausas saltadas seguidas. ¿Por qué no te gustan las pausas?",
    "Oye {name}, {n} pausas ignoradas. ¿Qué te lo impide? Son solo cinco minutos.",
    "¿Todavía nada, {name}? {n} pausas saltadas. A tu espalda le encantaría esta.",
    "Oye {name}, una mente descansada arregla bugs más rápido. Prueba esta.",
    "¿Trato hecho, {name}? Te tomas esta y luego a toda máquina.",
    "Oye {name}, tus ojos llevan {n} rondas pidiendo una pausa.",
  ],
};

/** Breaks skipped in a row before the nudge replaces the usual message. */
export const NUDGE_AFTER = 2;

export function pickNudge(lang: Lang, name: string, skipped: number, random = Math.random): string {
  const pool = NUDGES[lang];
  return withName(pool[Math.floor(random() * pool.length)], name).replaceAll("{n}", String(skipped));
}

/** Evening lines from 6 pm (or before 5 am), day lines otherwise. */
export function isEvening(now: Date): boolean {
  const h = now.getHours();
  return h >= 18 || h < 5;
}

/**
 * Picks a message for the break screen, avoiding the one shown last time.
 * `random` is injectable for tests.
 */
export function pickQuote(
  lang: Lang,
  name: string,
  now = new Date(),
  random = Math.random,
  last: string | null = null,
): string {
  const pool = QUOTES[lang][isEvening(now) ? "evening" : "day"];
  let template = pool[Math.floor(random() * pool.length)];
  if (template === last && pool.length > 1) template = pool[(pool.indexOf(template) + 1) % pool.length];
  return withName(template, name);
}

/** The raw template, so the caller can remember it and avoid repeats. */
export function templateOf(lang: Lang, message: string, name: string): string | null {
  const all = [...QUOTES[lang].day, ...QUOTES[lang].evening];
  return all.find((tpl) => withName(tpl, name) === message) ?? null;
}
