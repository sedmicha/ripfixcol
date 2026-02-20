use crate::ipfix;

#[derive(Debug)]
pub struct Template {
    pub id: u16,
    pub fields: Vec<TemplateField>,
}

#[derive(Debug)]
pub struct TemplateField {
    pub element: ipfix::elements::Element,
    pub length: u16,
}

impl TemplateField {
    pub fn is_variable_length(&self) -> bool {
        self.length == 65535
    }
}

pub struct TemplateManager {
    templates: Vec<Template>,
}

impl Template {
    pub fn skip_record<'a>(&self, data: &'a [u8]) -> Option<&'a [u8]> {
        //FIXME: variable length fields
        let skip_length = self.fields.iter().map(|f| f.length as usize).sum();
        if data.len() < skip_length {
            None
        } else {
            Some(&data[skip_length..])
        }
    }
}

impl TemplateManager {
    pub fn new() -> TemplateManager {
        TemplateManager {
            templates: Vec::new(),
        }
    }

    pub fn register(&mut self, template: Template) {
        match self.templates.binary_search_by_key(&template.id, |t| t.id) {
            Result::Ok(idx) => {
                println!("Replaced template {}", template.id);
                self.templates[idx] = template;
            }
            Result::Err(idx) => {
                println!("Registered new template {}", template.id);
                self.templates.insert(idx, template);
            }
        }
    }

    pub fn lookup(&self, id: u16) -> Option<&Template> {
        println!("Looking up template {}", id);
        match self.templates.binary_search_by_key(&id, |t| t.id) {
            Result::Ok(idx) => Some(&self.templates[idx]),
            Result::Err(idx) => None,
        }
    }
}
