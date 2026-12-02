/////////////////////////////////////////
/////////////////////////////////////////
///////////////PRZYKLAD 1////////////////
/////////////////////////////////////////
/////////////////////////////////////////
trait Describable{
    fn title(&self) -> String; //konczy sie srednikiem, kazdy typ ktory zaimplementuje describable, musi napisac wlasn wersje title

    fn preview(&self) -> String { //ma gotowe cialo - implementacja domyslna. skoro ma w srodku self.title, trait nie wie na jakiej s
        format!("Podglad: {}", self.title()) // strukturze zostanie wywolany, ale ma gwarancje, ze skoro typ implementuje Describable
    }; // to metode title() na pewno posiada
}

struct Article {
    headline: String,
    author: String,
}

impl Describable for Article {
    fn title(&self) -> String{ //piszemy wymagana metode title, pozniej automatycznie mozesz wywolac article.preview() z definicji traitu
        format!("{} (autor: {})", self.headline, self.author); // a ona w srodku wywola title() z article
    }

    //preview dziala automatucznie z wersji domyslnej
}

struct Video {
    name: String,
    seconds: u32,
}

impl Describable for Video {
    fn title(&self) -> String {
        self.name.clone() //bo metoda pozycza struct przez &self, a zwraca stringa na wlasnosc. nie da sie wyrwac pola name z pozyczonej struktury wiec robisz kopie
    }

    fn preview(&self) -> String { //dopisujac wlasne preview, nadpisujesz wersje domyslna. dla video wykona se ten konkretny kod, a domyslny trait zignorowany
        format!("Wideo [{}s]: {}", self.seconds, self.name)
    }
}

/////////////////////////////////////////
/////////////////////////////////////////
///////////////PRZYKLAD 2////////////////
/////////////////////////////////////////
/////////////////////////////////////////
fn show_one(item: &impl Describable) { //przekaz mi referencje do czegokolwiek, pod warunkiem ze ten typ implementuje describable
    println!("{}", item.preview()); //mozesz wywolac tylko metody z describable, nie dostaniesz sie do item.headline ani item.seconds, bo ta funkcja nie wie czy dsotala article, video czy inna strukture
    
}
//kazde impl jest niezalezne, 
fn show_two_different(a: &impl Describable, b: &impl Describable) {
    println!("{} | {}", a.preview(), b.preview());
}

//zamienia impl na generyki, dzieki temu wywolanie show_two_different(&article, &video)
//jesli jako a podasz &Article, kompilator ustawia T = Article i wymaga, zeby b rowniez nim bylo
fn show_two_same<T: Describable>(a: &T, b: &T) {
    println!("{} | {}", a.preview(), b.preview());
}

fn main() {
    println!("Hello, world!");
}
